//! Hook de espacios del plugin herdr.
//!
//! Única responsabilidad: mantener sincronizado el estado de espacios y
//! pestañas con las sesiones que crea, actualiza y cierra el núcleo de PORT.

use std::path::Path;

use port_plugin_api::{AgentState, SpaceHook};
use port_plugin_api::{PtyConfig, RunningApp};

use crate::state::{default_space, HostRequest, OwnSnapshot, TabOccupant, TabTerminal, NO_ACTIVE_SESSION};
use crate::viewer;
use crate::HerdrPlugin;

impl SpaceHook for HerdrPlugin {
    fn active_session(&self) -> usize {
        let s = self.state.read().unwrap();
        if let Some(space) = s.spaces.get(s.active_space_index) {
            if let Some(tab) = space.tabs.get(space.active_tab_index) {
                return tab.session_id().unwrap_or(NO_ACTIVE_SESSION);
            }
        }
        NO_ACTIVE_SESSION
    }

    fn active_space(&self) -> usize {
        self.state.read().unwrap().active_space_index
    }

    fn take_new_session_request(&self) -> bool {
        let mut s = self.state.write().unwrap();
        let s = &mut *s;
        let tab_exists = |tab_id: usize| {
            s.spaces
                .iter()
                .flat_map(|sp| sp.tabs.iter())
                .any(|t| t.id == tab_id)
        };
        s.host.take_next_shell(&tab_exists).is_some()
    }

    /// Entorno de herdr que se anuncia al panel que está por lanzarse.
    fn session_env(&self) -> Vec<(String, String)> {
        let s = self.state.read().unwrap();
        s.pending_panel_env()
    }

    /// Petición de una sesión que corre el visor de un subagente o un shell con cwd.
    fn take_spawn_session_request(&self) -> Option<PtyConfig> {
        let mut s = self.state.write().unwrap();
        let s = &mut *s;
        let tab_exists = |tab_id: usize| {
            s.spaces
                .iter()
                .flat_map(|sp| sp.tabs.iter())
                .any(|t| t.id == tab_id)
        };
        let req = s.host.take_next_spawn(&tab_exists)?;
        match req {
            HostRequest::Viewer { watch, .. } => Some(viewer::watch_command(
                &watch.presence_dir,
                &watch.session_hash,
                &watch.incarnation,
                &watch.agent_label,
            )),
            HostRequest::Shell { cwd, .. } => {
                let cwd = cwd?;
                Some(PtyConfig {
                    cwd: Some(cwd.to_string_lossy().into_owned()),
                    env: s.pending_panel_env(),
                    ..PtyConfig::default()
                })
            }
        }
    }

    fn on_session_created(&self, session_id: usize) {
        let mut s = self.state.write().unwrap();
        let Some(target) = s.host.take_in_flight() else {
            return;
        };

        match &target {
            HostRequest::Shell { panel, .. } => {
                if let Some(pane_id) = panel.as_ref() {
                    s.panel_reports.bind(pane_id, session_id);
                }
            }
            HostRequest::Viewer { .. } => {
                // Un visor no es un panel.
            }
        }

        let tab_id = target.tab_id();
        if s.tab_by_id_mut(tab_id).is_none() {
            return;
        }

        match target {
            HostRequest::Shell { .. } => {
                let Some(tab) = s.tab_by_id_mut(tab_id) else {
                    return;
                };
                // Si la pestaña ya está ocupada por un visor (pendiente o vivo),
                // el shell no pisa al visor ni su snapshot: conservarlo es lo que
                // permite restaurar y pedir un shell fresco como antes.
                if matches!(tab.occupant, TabOccupant::Own(_)) {
                    tab.occupant = TabOccupant::Own(TabTerminal::Live(session_id));
                }
            }
            HostRequest::Viewer { title, .. } => {
                let Some(tab) = s.tab_by_id_mut(tab_id) else {
                    return;
                };
                match &tab.occupant {
                    TabOccupant::Own(terminal) => {
                        let terminal = *terminal;
                        let prev_title = tab.title.clone();
                        tab.occupant = TabOccupant::Viewer {
                            session: TabTerminal::Live(session_id),
                            previous: OwnSnapshot {
                                terminal,
                                title: prev_title,
                            },
                        };
                    }
                    TabOccupant::Viewer { previous, .. } => {
                        let previous = previous.clone();
                        tab.occupant = TabOccupant::Viewer {
                            session: TabTerminal::Live(session_id),
                            previous,
                        };
                    }
                }
                tab.title = title;
            }
        }
    }

    fn update_session_app(&self, session_id: usize, app: Option<&RunningApp>) {
        let mut s = self.state.write().unwrap();
        for space in s.spaces.iter_mut() {
            for tab in space.tabs.iter_mut() {
                if tab.session_id() == Some(session_id)
                    && tab.viewer_session_id() != Some(session_id)
                {
                    tab.app = app.cloned();
                }
            }
        }
    }

    fn update_session_agent(&self, session_id: usize, state: AgentState, seen: bool) {
        let mut s = self.state.write().unwrap();
        if s.panel_reports
            .panel_state_live(session_id, crate::agents::now_ms())
        {
            return;
        }
        s.agents.insert(session_id, (state, seen));
    }

    fn take_close_session_request(&self) -> Option<usize> {
        let mut s = self.state.write().unwrap();
        s.host.take_close()
    }

    fn on_session_closed(&self, session_id: usize) {
        let mut s = self.state.write().unwrap();
        s.agents.remove(&session_id);
        s.closed_sessions.insert(session_id);

        // La sesión del visor no se lleva su pestaña: vuelve a su terminal
        // original con la sesión, el título y el bloqueo que tenía.
        let watched_ids: Vec<usize> = s
            .spaces
            .iter()
            .flat_map(|space| space.tabs.iter())
            .filter(|tab| tab.viewer_session_id() == Some(session_id))
            .map(|tab| tab.id)
            .collect();
        for tab_id in watched_ids {
            s.restore_watched_tab(tab_id);
        }

        // Quita la pestaña que pertenecía a esa sesión y reajusta su índice.
        let mut removed_tabs = Vec::new();
        for space in s.spaces.iter_mut() {
            space.tabs.retain(|t| {
                let keep = t.session_id() != Some(session_id);
                if !keep {
                    removed_tabs.push(t.id);
                }
                keep
            });
            space.clamp_active_tab();
        }
        for tab_id in removed_tabs {
            s.forget_tab(tab_id);
        }
        s.session_cwds.remove(&session_id);

        // Un espacio sin pestañas deja de existir.
        let previous_active = s.active_space_index;
        let active_survives = s
            .spaces
            .get(previous_active)
            .is_some_and(|space| !space.tabs.is_empty());
        let kept_before = s
            .spaces
            .iter()
            .take(previous_active.min(s.spaces.len()))
            .filter(|space| !space.tabs.is_empty())
            .count();
        s.spaces.retain(|space| !space.tabs.is_empty());

        if s.spaces.is_empty() {
            let mut space = default_space();
            if let Some(tab) = space.tabs.first_mut() {
                tab.occupant = TabOccupant::Own(TabTerminal::Pending);
                s.host.enqueue_shell(tab.id, None);
            }
            s.spaces.push(space);
            s.active_space_index = 0;
        } else if active_survives {
            s.active_space_index = kept_before;
        } else {
            s.active_space_index = kept_before.min(s.spaces.len() - 1);
        }
    }

    fn update_session_cwd(&self, session_id: usize, cwd: &Path, folder_name: &str) {
        let mut s = self.state.write().unwrap();
        s.session_cwds.insert(session_id, cwd.to_path_buf());

        let space_idx = s.spaces.iter().position(|space| {
            space.tabs.iter().any(|t| {
                t.session_id() == Some(session_id)
                    && !t.title.is_locked()
                    && t.viewer_session_id() != Some(session_id)
            })
        });
        let Some(space_idx) = space_idx else {
            return;
        };

        let cached_branch = s.git_branch_cache.get(cwd).map(|(b, _)| b.clone());
        let space = &mut s.spaces[space_idx];

        if !folder_name.is_empty() {
            space.name = folder_name.to_string();
        }

        for tab in space.tabs.iter_mut() {
            if tab.session_id() == Some(session_id) {
                tab.apply_cwd_name(folder_name);
            }
        }

        if let Some(branch) = cached_branch {
            space.branch = branch;
        }
    }
}
