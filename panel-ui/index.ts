import { activeTeam, definePanelExtension, moduleMounted, registerPanelExtension, state, teamModuleEnabled } from '@echo-agent/panel';
import QqOverlay from './QqOverlay.vue';
import { MODULE_ID, visibleAccounts } from './accounts';

registerPanelExtension(definePanelExtension({
  id: MODULE_ID,
  instancePlatform: 'qq',
  entries: [{
    id: 'manage', label: 'QQ', title: 'QQ 账号管理', icon: 'message',
    when: ({ teamId, core }) => visibleAccounts(teamId, core).length > 0,
  }],
  overlays: [{ id: 'manage', label: 'QQ 账号管理', component: QqOverlay }],
  hooks: {
    toolPresentation({ name }) {
      if (!moduleMounted(state, MODULE_ID) || !teamModuleEnabled(activeTeam(state), MODULE_ID)) return null;
      return ['send_private_msg', 'send_group_msg'].includes(name) ? { icon: 'message' } : null;
    },
  },
}));
