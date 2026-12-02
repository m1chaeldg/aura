use crate::input_registry::InputKey;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn handle_load_and_ai_input_change(
        &mut self,
        key: &InputKey,
        val: String,
        cx: &mut Context<Self>,
    ) {
        match key {
            InputKey::LoadIterations => {
                self.state.load_iterations_str = val;
            }
            InputKey::LoadConcurrency => {
                self.state.load_concurrency_str = val;
            }
            InputKey::LoadDelayMs => {
                self.state.load_delay_ms_str = val;
            }
            InputKey::LoadRampUpSecs => {
                self.state.load_ramp_up_str = val;
            }
            InputKey::LoadRampDownSecs => {
                self.state.load_ramp_down_str = val;
            }
            InputKey::LoadDurationSecs => {
                self.state.load_duration_str = val;
            }
            InputKey::LoadTargetRps => {
                self.state.load_target_rps_str = val;
            }
            InputKey::LoadStageVus(idx) => {
                if let Some(st) = self.state.load_stages.get_mut(*idx) {
                    st.0 = val;
                }
            }
            InputKey::LoadStageDurationSecs(idx) => {
                if let Some(st) = self.state.load_stages.get_mut(*idx) {
                    st.1 = val;
                }
            }
            InputKey::LoadThinkA => {
                self.state.load_think_a_str = val;
            }
            InputKey::LoadThinkB => {
                self.state.load_think_b_str = val;
            }
            InputKey::LoadBarrierGroupSize => {
                self.state.load_barrier_size_str = val;
            }
            InputKey::LoadBarrierTimeoutMs => {
                self.state.load_barrier_timeout_str = val;
            }
            InputKey::FlowWeightPercent => {
                self.state.set_active_flow_weight_str(&val);
                self.schedule_auto_save(cx);
            }
            InputKey::FlowLoopCount => {
                self.state.set_active_flow_loop_count_str(&val);
                self.schedule_auto_save(cx);
            }
            InputKey::FlowConditionIf => {
                self.state.set_active_flow_condition_if(val);
                self.schedule_auto_save(cx);
            }
            InputKey::FlowLoopWhile => {
                self.state.set_active_flow_loop_while(val);
                self.schedule_auto_save(cx);
            }
            InputKey::LoadDataFilePath => {
                self.state.load_data_file_path = val;
            }
            InputKey::LoadMaxDurationMs => {
                self.state.load_max_duration_ms_str = val;
            }
            InputKey::LoadMinSizeBytes => {
                self.state.load_min_size_bytes_str = val;
            }
            InputKey::LoadMaxSizeBytes => {
                self.state.load_max_size_bytes_str = val;
            }
            InputKey::LoadSlaP95Ms => {
                self.state.load_sla_p95_str = val;
            }
            InputKey::LoadSlaP99Ms => {
                self.state.load_sla_p99_str = val;
            }
            InputKey::LoadSlaErrorPct => {
                self.state.load_sla_err_str = val;
            }
            InputKey::LoadProfileName => {
                self.state.load_profile_name_str = val;
            }
            InputKey::LoadReqWeight(idx) => {
                if let Some(entry) = self.state.load_discovered_requests.get_mut(*idx) {
                    let flow = entry.request.flow.get_or_insert_with(Default::default);
                    flow.weight_percent = val.trim().parse::<u8>().ok();
                    self.state.sync_override_for_request_idx(*idx);
                }
            }
            InputKey::LoadReqLoop(idx) => {
                if let Some(entry) = self.state.load_discovered_requests.get_mut(*idx) {
                    let flow = entry.request.flow.get_or_insert_with(Default::default);
                    flow.loop_count = val.trim().parse::<u32>().ok().filter(|v| *v >= 1);
                    self.state.sync_override_for_request_idx(*idx);
                }
            }
            InputKey::LoadReqIf(idx) => {
                if let Some(entry) = self.state.load_discovered_requests.get_mut(*idx) {
                    let flow = entry.request.flow.get_or_insert_with(Default::default);
                    flow.condition_if = if val.trim().is_empty() {
                        None
                    } else {
                        Some(val)
                    };
                    self.state.sync_override_for_request_idx(*idx);
                }
            }
            InputKey::LoadReqWhile(idx) => {
                if let Some(entry) = self.state.load_discovered_requests.get_mut(*idx) {
                    let flow = entry.request.flow.get_or_insert_with(Default::default);
                    flow.loop_while = if val.trim().is_empty() {
                        None
                    } else {
                        Some(val)
                    };
                    self.state.sync_override_for_request_idx(*idx);
                }
            }
            InputKey::AiPromptInput => {
                self.state.ai_prompt_draft = val;
            }
            InputKey::AiCustomCliName => {
                self.state.ai_custom_cli_name = val;
            }
            InputKey::AiCustomCliCmd => {
                self.state.ai_custom_cli_cmd = val;
            }
            InputKey::AiCustomCliArgs => {
                self.state.ai_custom_cli_args = val;
            }
            InputKey::AiHttpName => {
                self.state.ai_http_name = val;
            }
            InputKey::AiHttpUrl => {
                self.state.ai_http_url = val;
            }
            InputKey::AiHttpModel => {
                self.state.ai_http_model = val;
            }
            InputKey::AiHttpApiKey => {
                self.state.ai_http_api_key = val;
            }
            _ => {}
        }
    }
}
