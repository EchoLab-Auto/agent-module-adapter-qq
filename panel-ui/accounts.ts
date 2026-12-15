import { activeTeam, moduleMounted, state, teamModuleEnabled, type InstanceStatus } from '@echo-agent/panel';

export const MODULE_ID = 'echo-agent.instance.qq';

// 按当前上游 + 人格选账号。无归属是协议中的全局实例，优先展示明确归属的账号。
export function visibleAccounts(teamId: string | null, core: string | null): InstanceStatus[] {
  if (!teamId || core !== (state.activeRegion ?? null) || !moduleMounted(state, MODULE_ID)) return [];
  const team = activeTeam(state, teamId);
  if (!team || !teamModuleEnabled(team, MODULE_ID)) return [];
  return state.instances
    .filter((row) => row.platform === 'qq' && (!row.persona || row.persona === teamId))
    .sort((a, b) => Number(!!b.persona) - Number(!!a.persona));
}
