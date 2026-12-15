#!/usr/bin/env bash
# =============================================================================
# agent-module-adapter-qq — 把适配器二进制安装到一个前缀（容器镜像 / rootfs / 本机）
#
# 背景：EchoAgentCore 自 2026-12 起不再内置任何平台适配器（Core 的 Dockerfile
# 不再克隆 / 构建 / 携带 `echo-adapter-qq`）。原先 Core 镜像里那段 QQ 专属安装
# 由本脚本承接：
#   1. cargo build --release -p agent-module-adapter-qq（可 --no-build 跳过）
#   2. 按 Core 的派生约定装成 `<prefix>/bin/echo-adapter-qq`（`command` 留空即
#      按平台名派生 `echo-adapter-<platform>` 去 PATH 里找）
#   3. 同目录放一个原包名 `<prefix>/bin/agent-module-adapter-qq` 的软链（旧配置
#      的 `command` 写原包名时也能命中）
#
# 与 deploy.sh 的分工：
#   - deploy.sh   部署给**本机 systemd 安装的 Core**（modules/<包名>/<包名> +
#                 重启 Core + 等平台重连 + 回滚）；
#   - 本脚本      只把二进制按派生名装进一个前缀（容器镜像 / rootfs），
#                 不碰 systemd、不重启任何服务。
#
# 派生镜像示例（Core 官方镜像不再自带适配器）：
#   # Dockerfile
#   # FROM ghcr.io/echolab-auto/echo-agent-core:<version>
#   # COPY echo-adapter-qq /usr/local/bin/echo-adapter-qq
#   # RUN ln -sf /usr/local/bin/echo-adapter-qq /usr/local/bin/agent-module-adapter-qq
#
# 用法：
#   scripts/install.sh                        # 构建并装到 /usr/local
#   scripts/install.sh --prefix ./rootfs      # 装进 staged rootfs
#   scripts/install.sh --no-build --binary target/release/agent-module-adapter-qq
#   scripts/install.sh --dry-run              # 只打印计划，不落盘
#
# 选项：
#   --prefix <dir>   安装前缀（默认 /usr/local）；二进制落 <prefix>/bin/
#   --binary <path>  使用已有产物（缺省 <repo>/target/release/agent-module-adapter-qq）
#   --no-build       跳过 cargo build，直接安装现有产物
#   --dry-run        只打印将要做的事，不落盘
#   -h, --help       显示本帮助
#
# 退出码：0 成功；1 失败；2 用法错误。
# =============================================================================
set -euo pipefail

REPO_ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)

PREFIX=/usr/local
OPT_BUILD=1
OPT_BINARY=""
DRY_RUN=0

die() {
    local code=1
    if [[ ${1:-} =~ ^[0-9]+$ ]]; then code=$1; shift; fi
    printf '错误：%s\n' "$*" >&2
    exit "$code"
}

usage() {
    cat <<'EOF'
用法：scripts/install.sh [选项]

构建 agent-module-adapter-qq 并按 Core 的派生约定安装到一个前缀：
  <prefix>/bin/echo-adapter-qq          （Core 按平台名派生去找的名字）
  <prefix>/bin/agent-module-adapter-qq  （原包名软链，旧配置兼容）

  --prefix <dir>   安装前缀（默认 /usr/local）；二进制落 <prefix>/bin/
  --binary <path>  使用已有产物（缺省 <repo>/target/release/agent-module-adapter-qq）
  --no-build       跳过 cargo build，直接安装现有产物
  --dry-run        只打印将要做的事，不落盘
  -h, --help       显示本帮助

本脚本不碰 systemd、不重启任何服务；本机 systemd 部署请用 scripts/deploy.sh。
EOF
}

while (($#)); do
    case "$1" in
        --prefix)
            [[ $# -ge 2 ]] || die 2 "--prefix 需要一个目录参数"
            PREFIX=$2
            shift
            ;;
        --prefix=*) PREFIX=${1#*=} ;;
        --binary)
            [[ $# -ge 2 ]] || die 2 "--binary 需要一个文件参数"
            OPT_BINARY=$2
            shift
            ;;
        --binary=*) OPT_BINARY=${1#*=} ;;
        --no-build) OPT_BUILD=0 ;;
        --dry-run) DRY_RUN=1 ;;
        -h|--help) usage; exit 0 ;;
        *) usage >&2; die 2 "未知选项：$1" ;;
    esac
    shift
done

[[ -n $PREFIX ]] || die 2 "--prefix 不能为空"

BINARY=${OPT_BINARY:-"$REPO_ROOT/target/release/agent-module-adapter-qq"}
if (( OPT_BUILD )); then
    command -v cargo >/dev/null 2>&1 || die "未找到 cargo（或加 --no-build 用已有产物）"
    echo "==> 构建 release 二进制（agent-module-adapter-qq）"
    if ! (cd "$REPO_ROOT" && cargo build --release --locked -p agent-module-adapter-qq); then
        echo "warning: --locked 构建失败，退化为无锁构建" >&2
        (cd "$REPO_ROOT" && cargo build --release -p agent-module-adapter-qq)
    fi
fi
[[ -f $BINARY ]] || die "构建产物不存在：$BINARY（先构建，或用 --binary 指定）"
[[ -x $BINARY ]] || die "构建产物不可执行：$BINARY"

BIN_DIR="$PREFIX/bin"
DEST="$BIN_DIR/echo-adapter-qq"
ALIAS="$BIN_DIR/agent-module-adapter-qq"

echo "==> 安装目标：$DEST"
echo "    别名：    $ALIAS -> echo-adapter-qq"
if (( DRY_RUN )); then
    echo "(dry-run：未落盘)"
    exit 0
fi

install -d -m 755 "$BIN_DIR"
tmp=""
cleanup() {
    if [[ -n $tmp ]]; then rm -f -- "$tmp"; fi
}
trap cleanup EXIT
tmp=$(mktemp "$BIN_DIR/.echo-adapter-qq.new.XXXXXX")
install -m 755 "$BINARY" "$tmp"
mv -f -- "$tmp" "$DEST"
tmp=""
ln -sfn "echo-adapter-qq" "$ALIAS"
echo "==> 完成：$DEST"
