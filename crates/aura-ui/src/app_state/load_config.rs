//! Load-runner configuration builder and per-request flow-control setters on `AuraAppState`.

use super::{AuraAppState, LoadThinkMode};
use aura_core::model::AuraRequest;
use std::path::PathBuf;

impl AuraAppState {
    pub fn build_load_runner_config(&self) -> aura_engine::RunnerConfig {
        use aura_core::model::ThinkTimeConfig;
        use aura_engine::{LoadProfileMode, LoadStage, RunnerConfig, SynchronizingTimerConfig};

        let total_iterations = self
            .load_iterations_str
            .trim()
            .parse::<usize>()
            .unwrap_or(10)
            .max(1);
        let concurrency = self
            .load_concurrency_str
            .trim()
            .parse::<usize>()
            .unwrap_or(2)
            .max(1);
        let delay_ms = self.load_delay_ms_str.trim().parse::<u64>().unwrap_or(0);
        let target_rps = if self.load_target_rps_enabled {
            self.load_target_rps_str
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| *v > 0.0)
        } else {
            None
        };
        let think_time = match self.load_think_mode {
            LoadThinkMode::None => ThinkTimeConfig::None,
            LoadThinkMode::Uniform => ThinkTimeConfig::Uniform {
                min_ms: self.load_think_a_str.trim().parse::<u64>().unwrap_or(0),
                max_ms: self.load_think_b_str.trim().parse::<u64>().unwrap_or(0),
            },
            LoadThinkMode::Gaussian => ThinkTimeConfig::Gaussian {
                mean_ms: self
                    .load_think_a_str
                    .trim()
                    .parse::<f64>()
                    .unwrap_or(0.0)
                    .max(0.0),
                stddev_ms: self
                    .load_think_b_str
                    .trim()
                    .parse::<f64>()
                    .unwrap_or(0.0)
                    .max(0.0),
            },
        };
        let sync_barrier = if self.load_barrier_enabled {
            Some(SynchronizingTimerConfig {
                group_size: self
                    .load_barrier_size_str
                    .trim()
                    .parse::<usize>()
                    .unwrap_or(2)
                    .max(2),
                timeout_ms: self
                    .load_barrier_timeout_str
                    .trim()
                    .parse::<u64>()
                    .unwrap_or(5000)
                    .max(50),
            })
        } else {
            None
        };
        let weighted_routing = self.load_weighted_routing;
        let data_feeder = if self.load_data_enabled && !self.load_data_file_path.trim().is_empty() {
            let resolved_path = match &self.workspace_store.workspace_root {
                Some(root) => aura_sync::resolve_workspace_path(root, &self.load_data_file_path)
                    .display()
                    .to_string(),
                None => self.load_data_file_path.trim().to_string(),
            };
            Some(aura_engine::DataFeederConfig {
                enabled: true,
                file_path: resolved_path,
                sharing_mode: self.load_data_sharing,
                eof_behavior: self.load_data_eof,
                ..Default::default()
            })
        } else {
            None
        };
        let sample_assertions = aura_engine::PerformanceAssertionConfig {
            max_duration_ms: self
                .load_max_duration_ms_str
                .trim()
                .parse::<u64>()
                .ok()
                .filter(|&v| v > 0),
            min_size_bytes: self
                .load_min_size_bytes_str
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|&v| v > 0),
            max_size_bytes: self
                .load_max_size_bytes_str
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|&v| v > 0),
        };
        let max_p95_ms = self
            .load_sla_p95_str
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|&v| v > 0);
        let max_p99_ms = self
            .load_sla_p99_str
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|&v| v > 0);
        let max_error_rate_percent = self
            .load_sla_err_str
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|&v| v >= 0.0);
        let sla_thresholds =
            if max_p95_ms.is_some() || max_p99_ms.is_some() || max_error_rate_percent.is_some() {
                Some(aura_engine::SlaThresholds {
                    max_p95_ms,
                    max_p99_ms,
                    max_error_rate_percent,
                })
            } else {
                None
            };

        let (ramp_up_secs, ramp_down_secs, duration_secs, stages) = match self.load_profile_mode {
            LoadProfileMode::FixedIterations => (
                self.load_ramp_up_str
                    .trim()
                    .parse::<f64>()
                    .unwrap_or(0.0)
                    .max(0.0),
                0.0,
                None,
                Vec::new(),
            ),
            LoadProfileMode::Duration => (
                0.0,
                0.0,
                Some(
                    self.load_duration_str
                        .trim()
                        .parse::<f64>()
                        .unwrap_or(15.0)
                        .max(0.5),
                ),
                Vec::new(),
            ),
            LoadProfileMode::RampUpDown => (
                self.load_ramp_up_str
                    .trim()
                    .parse::<f64>()
                    .unwrap_or(5.0)
                    .max(0.0),
                self.load_ramp_down_str
                    .trim()
                    .parse::<f64>()
                    .unwrap_or(5.0)
                    .max(0.0),
                Some(
                    self.load_duration_str
                        .trim()
                        .parse::<f64>()
                        .unwrap_or(20.0)
                        .max(1.0),
                ),
                Vec::new(),
            ),
            LoadProfileMode::SteppedStages => {
                let stages = self
                    .load_stages
                    .iter()
                    .map(|(vus, secs)| {
                        LoadStage::new(
                            vus.trim().parse::<usize>().unwrap_or(1).max(1),
                            secs.trim().parse::<f64>().unwrap_or(5.0).max(0.1),
                        )
                    })
                    .collect();
                (0.0, 0.0, None, stages)
            }
        };

        RunnerConfig {
            total_iterations,
            concurrency,
            delay_ms,
            ramp_up_secs,
            ramp_down_secs,
            duration_secs,
            stages,
            target_rps,
            think_time,
            sync_barrier,
            weighted_routing,
            data_feeder,
            sample_assertions,
            sla_thresholds,
        }
    }

    pub fn toggle_active_flow_once_per_run(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            let flow = tab
                .request
                .flow
                .get_or_insert_with(aura_core::model::FlowControl::default);
            flow.once_per_run = !flow.once_per_run;
            tab.mark_dirty(true);
            tab.sync_spec_from_request();
        }
    }

    pub fn set_active_flow_weight_str(&mut self, text: &str) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            let val = text.trim().parse::<u8>().ok().map(|v| v.clamp(1, 100));
            let flow = tab
                .request
                .flow
                .get_or_insert_with(aura_core::model::FlowControl::default);
            flow.weight_percent = val;
            tab.mark_dirty(true);
            tab.sync_spec_from_request();
        }
    }

    pub fn set_active_flow_loop_count_str(&mut self, text: &str) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            let val = text.trim().parse::<u32>().ok().filter(|&v| v > 1);
            let flow = tab
                .request
                .flow
                .get_or_insert_with(aura_core::model::FlowControl::default);
            flow.loop_count = val;
            tab.mark_dirty(true);
            tab.sync_spec_from_request();
        }
    }

    pub fn set_active_flow_condition_if(&mut self, text: String) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            let flow = tab
                .request
                .flow
                .get_or_insert_with(aura_core::model::FlowControl::default);
            flow.condition_if = if text.trim().is_empty() {
                None
            } else {
                Some(text)
            };
            tab.mark_dirty(true);
            tab.sync_spec_from_request();
        }
    }

    pub fn set_active_flow_loop_while(&mut self, text: String) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            let flow = tab
                .request
                .flow
                .get_or_insert_with(aura_core::model::FlowControl::default);
            flow.loop_while = if text.trim().is_empty() {
                None
            } else {
                Some(text)
            };
            tab.mark_dirty(true);
            tab.sync_spec_from_request();
        }
    }

    /// Returns `(relative_path, display_label)` pairs for all folders in the active workspace tree.
    pub fn workspace_folder_options(&self) -> Vec<(String, String)> {
        let Some(root) = &self.workspace_store.workspace_root else {
            return Vec::new();
        };
        self.workspace_store
            .all_folders()
            .into_iter()
            .map(|abs| {
                let rel = aura_sync::to_workspace_relative_string(root, &abs);
                (rel.clone(), rel)
            })
            .collect()
    }

    /// Human-readable label for the currently selected load test target scope.
    pub fn load_target_scope_label(&self) -> String {
        match &self.load_target_scope {
            aura_sync::LoadTargetScope::ActiveRequest => "Active Request".to_string(),
            aura_sync::LoadTargetScope::Workspace => {
                let count = self
                    .load_discovered_requests
                    .iter()
                    .filter(|r| r.included)
                    .count();
                format!("Entire Workspace ({count})")
            }
            aura_sync::LoadTargetScope::Folder { relative_path } => {
                let count = self
                    .load_discovered_requests
                    .iter()
                    .filter(|r| r.included)
                    .count();
                format!("Folder: {relative_path} ({count})")
            }
        }
    }

    /// Builds a `TemplateContext` for load testing, respecting `load_env_override` if set.
    pub fn template_context_for_load(&self) -> aura_core::templating::TemplateContext {
        let mut ctx = self.active_template_context();
        if let Some(ref env_name) = self.load_env_override {
            if let Some(profile) = self
                .environments
                .iter()
                .find(|e| e.1.name.eq_ignore_ascii_case(env_name))
            {
                ctx.environment_vars.clear();
                for var in &profile.1.variables {
                    if var.enabled && !var.key.trim().is_empty() {
                        ctx.environment_vars
                            .insert(var.key.trim().to_string(), var.value.clone());
                    }
                }
            }
        }
        ctx
    }

    /// Applies `load_request_overrides` onto `load_discovered_requests`.
    pub fn apply_overrides_to_discovered_requests(&mut self) {
        for entry in &mut self.load_discovered_requests {
            if let Some(ov) = self.load_request_overrides.get(&entry.relative_path) {
                entry.included = ov.included;
                let flow = entry.request.flow.get_or_insert_with(Default::default);
                if let Some(w) = ov.weight_percent {
                    flow.weight_percent = Some(w);
                }
                if let Some(o) = ov.once_per_run {
                    flow.once_per_run = o;
                }
                if let Some(l) = ov.loop_count {
                    flow.loop_count = Some(l);
                }
                if let Some(ref cond) = ov.condition_if {
                    flow.condition_if = if cond.trim().is_empty() {
                        None
                    } else {
                        Some(cond.clone())
                    };
                }
                if let Some(ref w_cond) = ov.loop_while {
                    flow.loop_while = if w_cond.trim().is_empty() {
                        None
                    } else {
                        Some(w_cond.clone())
                    };
                }
            }
        }
    }

    /// Records an override entry for a discovered request so saving profiles preserves inline edits.
    pub fn sync_override_for_request_idx(&mut self, idx: usize) {
        let Some(entry) = self.load_discovered_requests.get(idx) else {
            return;
        };
        let flow = entry.request.flow.as_ref();
        self.load_request_overrides.insert(
            entry.relative_path.clone(),
            aura_sync::LoadProfileRequestOverride {
                relative_path: entry.relative_path.clone(),
                included: entry.included,
                weight_percent: flow.and_then(|f| f.weight_percent),
                once_per_run: flow.map(|f| f.once_per_run),
                loop_count: flow.and_then(|f| f.loop_count),
                condition_if: flow.and_then(|f| f.condition_if.clone()),
                loop_while: flow.and_then(|f| f.loop_while.clone()),
            },
        );
    }

    /// Assembles the effective list of `AuraRequest`s to execute for the current target scope.
    pub fn effective_load_requests(&self) -> Vec<AuraRequest> {
        match &self.load_target_scope {
            aura_sync::LoadTargetScope::ActiveRequest => self
                .active_tab()
                .map(|t| {
                    vec![self.resolved_request_for_execution(&t.request, t.file_path.as_deref())]
                })
                .unwrap_or_default(),
            aura_sync::LoadTargetScope::Workspace | aura_sync::LoadTargetScope::Folder { .. } => {
                if !self.load_discovered_requests.is_empty() {
                    self.load_discovered_requests
                        .iter()
                        .filter(|e| e.included)
                        .map(|e| e.request.clone())
                        .collect()
                } else {
                    self.collections
                        .iter()
                        .flat_map(|c| c.requests.iter().cloned())
                        .collect()
                }
            }
        }
    }

    /// Serializes current Load Tester state into a `WorkspaceLoadProfile`.
    pub fn to_workspace_load_profile(&self) -> aura_sync::WorkspaceLoadProfile {
        let data_feeder_path = if self.load_data_file_path.trim().is_empty() {
            None
        } else if let Some(ref root) = self.workspace_store.workspace_root {
            let p = PathBuf::from(self.load_data_file_path.trim());
            if p.starts_with(root) {
                Some(aura_sync::to_workspace_relative_string(root, &p))
            } else {
                Some(self.load_data_file_path.trim().to_string())
            }
        } else {
            Some(self.load_data_file_path.trim().to_string())
        };

        let profile_mode = match self.load_profile_mode {
            aura_engine::LoadProfileMode::FixedIterations => "FixedIterations",
            aura_engine::LoadProfileMode::Duration => "Duration",
            aura_engine::LoadProfileMode::RampUpDown => "RampUpDown",
            aura_engine::LoadProfileMode::SteppedStages => "SteppedStages",
        }
        .to_string();

        let think_mode = match self.load_think_mode {
            LoadThinkMode::None => "None",
            LoadThinkMode::Uniform => "Uniform",
            LoadThinkMode::Gaussian => "Gaussian",
        }
        .to_string();

        let data_sharing = match self.load_data_sharing {
            aura_engine::DataSharingMode::AllVUs => "AllVUs",
            aura_engine::DataSharingMode::PerVU => "PerVU",
        }
        .to_string();

        let data_eof = match self.load_data_eof {
            aura_engine::DataEofBehavior::Recycle => "Recycle",
            aura_engine::DataEofBehavior::StopVuOnEof => "StopVuOnEof",
        }
        .to_string();

        let stages = self
            .load_stages
            .iter()
            .map(|(v, s)| {
                (
                    v.trim().parse::<usize>().unwrap_or(5).max(1),
                    s.trim().parse::<f64>().unwrap_or(5.0).max(0.1),
                )
            })
            .collect();

        let mut overrides: Vec<aura_sync::LoadProfileRequestOverride> =
            self.load_request_overrides.values().cloned().collect();
        overrides.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

        aura_sync::WorkspaceLoadProfile {
            name: if self.load_profile_name_str.trim().is_empty() {
                "Default Profile".to_string()
            } else {
                self.load_profile_name_str.trim().to_string()
            },
            target_scope: self.load_target_scope.clone(),
            environment_name: self.load_env_override.clone(),
            profile_mode,
            total_iterations: self.load_iterations_str.trim().parse().unwrap_or(20).max(1),
            concurrency: self.load_concurrency_str.trim().parse().unwrap_or(4).max(1),
            delay_ms: self.load_delay_ms_str.trim().parse().unwrap_or(0),
            ramp_up_secs: self.load_ramp_up_str.trim().parse().unwrap_or(0.0),
            ramp_down_secs: self.load_ramp_down_str.trim().parse().unwrap_or(0.0),
            duration_secs: self
                .load_duration_str
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| *v > 0.0),
            stages,
            target_rps: if self.load_target_rps_enabled {
                self.load_target_rps_str
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|v| *v > 0.0)
            } else {
                None
            },
            think_mode,
            think_a: self.load_think_a_str.trim().parse().unwrap_or(0.0),
            think_b: self.load_think_b_str.trim().parse().unwrap_or(0.0),
            sync_barrier_enabled: self.load_barrier_enabled,
            sync_barrier_group_size: self
                .load_barrier_size_str
                .trim()
                .parse()
                .unwrap_or(4)
                .max(2),
            sync_barrier_timeout_ms: self
                .load_barrier_timeout_str
                .trim()
                .parse()
                .unwrap_or(5000)
                .max(50),
            weighted_routing: self.load_weighted_routing,
            data_feeder_enabled: self.load_data_enabled,
            data_feeder_path,
            data_sharing,
            data_eof,
            max_duration_ms: self
                .load_max_duration_ms_str
                .trim()
                .parse()
                .ok()
                .filter(|&v| v > 0),
            min_size_bytes: self
                .load_min_size_bytes_str
                .trim()
                .parse()
                .ok()
                .filter(|&v| v > 0),
            max_size_bytes: self
                .load_max_size_bytes_str
                .trim()
                .parse()
                .ok()
                .filter(|&v| v > 0),
            sla_p95_ms: self.load_sla_p95_str.trim().parse().ok().filter(|&v| v > 0),
            sla_p99_ms: self.load_sla_p99_str.trim().parse().ok().filter(|&v| v > 0),
            sla_error_rate_percent: self
                .load_sla_err_str
                .trim()
                .parse()
                .ok()
                .filter(|&v| v >= 0.0),
            request_overrides: overrides,
        }
    }

    /// Applies a `WorkspaceLoadProfile` to Load Tester UI state.
    pub fn apply_workspace_load_profile(&mut self, profile: &aura_sync::WorkspaceLoadProfile) {
        self.load_profile_name_str = profile.name.clone();
        self.load_target_scope = profile.target_scope.clone();
        self.load_use_collection = !matches!(
            profile.target_scope,
            aura_sync::LoadTargetScope::ActiveRequest
        );
        self.load_env_override = profile.environment_name.clone();
        self.load_profile_mode = match profile.profile_mode.as_str() {
            "Duration" => aura_engine::LoadProfileMode::Duration,
            "RampUpDown" => aura_engine::LoadProfileMode::RampUpDown,
            "SteppedStages" => aura_engine::LoadProfileMode::SteppedStages,
            _ => aura_engine::LoadProfileMode::FixedIterations,
        };
        self.load_iterations_str = profile.total_iterations.to_string();
        self.load_concurrency_str = profile.concurrency.to_string();
        self.load_delay_ms_str = profile.delay_ms.to_string();
        self.load_ramp_up_str = profile.ramp_up_secs.to_string();
        self.load_ramp_down_str = profile.ramp_down_secs.to_string();
        self.load_duration_str = profile.duration_secs.unwrap_or(20.0).to_string();
        if !profile.stages.is_empty() {
            self.load_stages = profile
                .stages
                .iter()
                .map(|(v, s)| (v.to_string(), s.to_string()))
                .collect();
        }
        self.load_target_rps_enabled = profile.target_rps.is_some();
        self.load_target_rps_str = profile.target_rps.unwrap_or(50.0).to_string();
        self.load_think_mode = match profile.think_mode.as_str() {
            "Uniform" => LoadThinkMode::Uniform,
            "Gaussian" => LoadThinkMode::Gaussian,
            _ => LoadThinkMode::None,
        };
        self.load_think_a_str = profile.think_a.to_string();
        self.load_think_b_str = profile.think_b.to_string();
        self.load_barrier_enabled = profile.sync_barrier_enabled;
        self.load_barrier_size_str = profile.sync_barrier_group_size.to_string();
        self.load_barrier_timeout_str = profile.sync_barrier_timeout_ms.to_string();
        self.load_weighted_routing = profile.weighted_routing;
        self.load_data_enabled = profile.data_feeder_enabled;
        self.load_data_file_path = profile.data_feeder_path.clone().unwrap_or_default();
        self.load_data_sharing = if profile.data_sharing == "PerVU" {
            aura_engine::DataSharingMode::PerVU
        } else {
            aura_engine::DataSharingMode::AllVUs
        };
        self.load_data_eof = if profile.data_eof == "StopVuOnEof" {
            aura_engine::DataEofBehavior::StopVuOnEof
        } else {
            aura_engine::DataEofBehavior::Recycle
        };
        self.load_max_duration_ms_str = profile
            .max_duration_ms
            .map(|v| v.to_string())
            .unwrap_or_default();
        self.load_min_size_bytes_str = profile
            .min_size_bytes
            .map(|v| v.to_string())
            .unwrap_or_default();
        self.load_max_size_bytes_str = profile
            .max_size_bytes
            .map(|v| v.to_string())
            .unwrap_or_default();
        self.load_sla_p95_str = profile
            .sla_p95_ms
            .map(|v| v.to_string())
            .unwrap_or_default();
        self.load_sla_p99_str = profile
            .sla_p99_ms
            .map(|v| v.to_string())
            .unwrap_or_default();
        self.load_sla_err_str = profile
            .sla_error_rate_percent
            .map(|v| v.to_string())
            .unwrap_or_default();
        self.load_request_overrides = profile
            .request_overrides
            .iter()
            .map(|o| (o.relative_path.clone(), o.clone()))
            .collect();
        self.apply_overrides_to_discovered_requests();
    }
}
