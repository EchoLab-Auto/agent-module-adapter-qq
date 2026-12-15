<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import Button from '@echolab-auto/ui-frame/components/NeumorphismButton';
import { InstanceUiRenderer, isPending, scopedKey, sendCommand, sendPending, state } from '@echo-agent/panel';
import { visibleAccounts } from './accounts';

const props = defineProps<{ teamId: string | null; sessionId: string }>();
const core = computed(() => state.activeRegion ?? null);
const accounts = computed(() => visibleAccounts(props.teamId, core.value));
const selected = ref('');
const account = computed(() => accounts.value.find((row) => row.name === selected.value) ?? accounts.value[0]);
const key = computed(() => scopedKey(core.value, account.value?.name ?? ''));
const documentState = computed(() => {
  const doc = state.instanceUiByKey[key.value];
  return doc && typeof doc === 'object' ? doc as Record<string, unknown> : null;
});
watch([core, () => props.teamId], () => { selected.value = ''; });

function refresh() {
  if (state.connected && account.value) sendCommand('RequestInstanceStatus', core.value ?? undefined);
}
onMounted(refresh);

type Op = 'start' | 'stop' | 'restart';
function pendingKey(op: Op, name: string) {
  return `instance:${op}:${core.value ?? ''}:${name}`;
}
const disabled = computed(() => {
  const row = account.value;
  return !row || !state.connected || (['start', 'stop', 'restart'] as const)
    .some((op) => isPending(pendingKey(op, row.name)));
});
function run(op: Op) {
  const row = account.value;
  if (!row || disabled.value) return;
  const target = { name: row.name };
  const command = op === 'start' ? { StartInstance: target } : op === 'stop'
    ? { StopInstance: target } : { RestartInstance: target };
  sendPending(command, pendingKey(op, row.name), core.value ?? undefined);
}
</script>

<template>
  <section v-if="account" class="qq-panel">
    <header>
      <h2>QQ 账号管理</h2>
      <Button :size="32" variant="glass" :disabled="!state.connected" @click="refresh">刷新</Button>
    </header>
    <nav v-if="accounts.length > 1" aria-label="切换 QQ 实例">
      <Button v-for="row in accounts" :key="row.name" :size="32" variant="glass"
        :pressed="account.name === row.name" @click="selected = row.name">{{ row.name }}</Button>
    </nav>
    <div class="status">
      <strong>{{ account.display_name || account.name }}</strong>
      <span role="status">{{ !state.connected ? '面板已断线' : !account.running ? '已停止' : account.connected ? '在线' : '未连接' }}</span>
      <span v-if="account.self_id">{{ account.self_id }}</span>
      <div class="operations">
        <Button :size="32" variant="glass" :disabled="disabled" @click="run(account.running ? 'stop' : 'start')">
          {{ account.running ? '停止' : '启动' }}
        </Button>
        <Button :size="32" variant="glass" :disabled="disabled" @click="run('restart')">重启</Button>
      </div>
    </div>
    <!-- 登录二维码等临时状态随实例销毁，不进入共享 store。 -->
    <InstanceUiRenderer v-if="account.ui" :key="key" :descriptor="account.ui" :state="documentState"
      :meta="{ core, instance: account.name, displayName: account.display_name, running: account.running, connected: account.connected }"
      :disabled="disabled" />
    <p v-else>当前适配器未提供管理表单。</p>
  </section>
</template>

<style scoped>
.qq-panel { display: grid; gap: 16px; min-width: 0; }
header, nav, .status, .operations { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
header { justify-content: space-between; }
h2 { font-size: 17px; margin: 0; }
.status { padding-block: 10px; border-block: 1px solid var(--nm-border-color); font-size: 13px; }
.operations { margin-inline-start: auto; }
</style>
