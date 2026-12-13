#!/usr/bin/env bash
# Installs the latest released wf for this machine.
#
#   curl -fsSL https://raw.githubusercontent.com/ianwijma/instant-wireframe/main/install.sh | bash
#
# Options (after `bash -s --` when piping, or as environment variables):
#   --pre            also consider pre-releases            (WF_PRE=1)
#   --version X.Y.Z  install exactly this version          (WF_VERSION=X.Y.Z)
#   --dir PATH       install into PATH, default ~/.local/bin (WF_INSTALL_DIR=PATH)
#   --no-modify-path do not add the install directory to your shell's startup file (WF_NO_MODIFY_PATH=1)
#
# By default it installs the latest full release; pre-releases (X.Y.Z-rc.N) only with --pre. It downloads the archive for
# this platform from the GitHub release over https, checks it against the release's SHA256SUMS, and puts the `wf`
# binary in the install directory. If that directory is not on your PATH, one line is added to your shell's startup file
# (~/.bashrc, ~/.zshrc, fish config or ~/.profile); nothing else is changed.
# Linux (x86_64, aarch64) and macOS (Intel, Apple silicon). On Windows, use WSL.
#
# The newest version comes from the GitHub API. If the API refuses (anonymous limit: 60 requests an hour per IP) the
# script falls back to the https://github.com/<repo>/releases/latest redirect. --pre has no fallback: pass --version, or
# set GITHUB_TOKEN (or GH_TOKEN), which is sent to api.github.com only.
#
# Test only: WF_RELEASE_BASE_URL=<url> replaces the GitHub release and API locations (it expects
# <url>/v<version>/<archive>, <url>/v<version>/SHA256SUMS, <url>/latest.json for the latest full release and
# <url>/releases.json for the release list) and allows plain http. Never set it for a real install.
set -euo pipefail

# Everything runs from main, called on the last line, so a download that was cut off halfway runs nothing.
main() {
  local repo="ianwijma/instant-wireframe"
  local version="${WF_VERSION:-}" dir="${WF_INSTALL_DIR:-$HOME/.local/bin}"
  local no_path="${WF_NO_MODIFY_PATH:-}" pre="${WF_PRE:-}"
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --pre) pre=1 ;;
      --version) version="${2:?--version needs a value}"; shift ;;
      --no-modify-path) no_path=1 ;;
      --dir) dir="${2:?--dir needs a value}"; shift ;;
      -h | --help) sed -n '2,20p' "${BASH_SOURCE[0]:-/dev/null}" 2>/dev/null | sed 's/^# \{0,1\}//'; return 0 ;;
      *) die "unknown option: $1" ;;
    esac
    shift
  done
  version="${version#v}"

  # https only, unless the test override is set.
  proto="=https"
  download_base="https://github.com/${repo}/releases/download"
  latest_url="https://api.github.com/repos/${repo}/releases/latest"
  list_url="https://api.github.com/repos/${repo}/releases?per_page=30"
  web_latest_url="https://github.com/${repo}/releases/latest"
  if [[ -n "${WF_RELEASE_BASE_URL:-}" ]]; then
    web_latest_url="${WF_RELEASE_BASE_URL%/}/releases/latest"
    proto="=http,https"
    download_base="${WF_RELEASE_BASE_URL%/}"
    latest_url="${WF_RELEASE_BASE_URL%/}/latest.json"
    list_url="${WF_RELEASE_BASE_URL%/}/releases.json"
    say "TEST MODE: using ${WF_RELEASE_BASE_URL}"
  fi

  need curl
  need tar
  local os arch target
  case "$(uname -s)" in
    # Linux builds are static musl: they run on any distribution.
    Linux) os=unknown-linux-musl ;;
    Darwin) os=apple-darwin ;;
    MINGW* | MSYS* | CYGWIN*) die "native Windows is not supported yet. Use WSL: https://learn.microsoft.com/windows/wsl/install" ;;
    *) die "unsupported system: $(uname -s). wf supports Linux and macOS (Windows: use WSL)." ;;
  esac
  case "$(uname -m)" in
    x86_64 | amd64) arch=x86_64 ;;
    arm64 | aarch64) arch=aarch64 ;;
    *) die "unsupported processor: $(uname -m). wf supports x86_64 and aarch64." ;;
  esac
  target="${arch}-${os}"

  if [[ -z "$version" ]]; then
    local rc=0
    if [[ -n "$pre" ]]; then
      version="$(latest "$list_url")" || rc=$?
      if [[ "$rc" == 2 ]]; then
        die "the GitHub API refused the request (rate limit hit?) and --pre has no fallback. Run again with --version X.Y.Z, or set GITHUB_TOKEN"
      fi
      [[ -n "$version" ]] || die "no release found for ${repo}"
    else
      version="$(latest "$latest_url")" || rc=$?
      if [[ "$rc" == 2 ]]; then
        say "The GitHub API refused the request (rate limit hit?); using the release redirect instead."
        version="$(latest_from_redirect)" || version=""
        [[ -n "$version" ]] || die "the GitHub API refused the request (rate limit hit?) and the release redirect failed too. Run again with --version X.Y.Z, or set GITHUB_TOKEN"
      fi
      [[ -n "$version" ]] || die "no full release found for ${repo} (pre-releases only? run again with --pre)"
    fi
  fi
  [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] || die "not a version: ${version}"

  local asset="wf-${version}-${target}.tar.gz"
  local base="${download_base}/v${version}"
  # Work inside the install directory, not the system temp dir: /tmp may be mounted noexec, which would stop the
  # smoke test below. The folder is removed on every exit path.
  mkdir -p "$dir"
  local tmp
  tmp="$(mktemp -d "${dir%/}/.wf-install.XXXXXX")"
  # shellcheck disable=SC2064
  trap "rm -rf '$tmp'" EXIT

  say "Downloading wf ${version} for ${target}"
  fetch "${base}/${asset}" "$tmp/$asset" || die "could not download ${asset} (is there a build of ${version} for ${target}?)"
  fetch "${base}/SHA256SUMS" "$tmp/SHA256SUMS" || die "could not download the checksums"

  local want got
  want="$(awk -v f="$asset" '{ n = $2; sub(/^\*/, "", n); if (n == f) print $1 }' "$tmp/SHA256SUMS" | head -n 1)"
  [[ -n "$want" ]] || die "SHA256SUMS has no entry for ${asset}"
  got="$(sha256 "$tmp/$asset")"
  [[ "$want" == "$got" ]] || die "checksum mismatch for ${asset}; nothing was installed"

  mkdir "$tmp/out"
  tar -xzf "$tmp/$asset" -C "$tmp/out" wf
  chmod 755 "$tmp/out/wf"
  local said
  said="$("$tmp/out/wf" --version 2>/dev/null || true)"
  [[ "$said" == "wf ${version}" ]] || die "the downloaded wf does not run here or reports \"${said}\"; nothing was installed"

  # Copy next to the destination, then rename: an existing wf is replaced in one step, also while it is running.
  cp "$tmp/out/wf" "$dir/.wf.new.$$"
  mv -f "$dir/.wf.new.$$" "$dir/wf"

  say "Installed wf ${version} to ${dir}/wf"
  case ":${PATH}:" in
    *":${dir}:"*) ;;
    *)
      if [[ -n "$no_path" ]]; then
        say "${dir} is not on your PATH. Add it:  export PATH=\"${dir}:\$PATH\""
      else
        add_to_path "$dir"
      fi
      ;;
  esac
  say "Run:  wf -h"
}

say() { printf '%s\n' "$*"; }
die() { printf 'install.sh: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "\`$1\` is required"; }

# add_to_path <dir>: appends one PATH line to the startup file of the user's shell, once.
add_to_path() {
  local d="$1" shell rc line shown
  shell="$(basename "${SHELL:-}")"
  # Only the "$HOME/" prefix (or HOME itself) becomes $HOME; /home/ian2/bin must stay as it is when HOME=/home/ian.
  shown="$d"
  if [[ -n "${HOME:-}" && "$HOME" != "/" ]]; then
    # shellcheck disable=SC2016 # the literal text $HOME is wanted, it is shown to the user
    if [[ "$d" == "$HOME" ]]; then shown='$HOME'
    elif [[ "$d" == "${HOME%/}/"* ]]; then shown="\$HOME/${d#"${HOME%/}"/}"; fi
  fi
  case "$shell" in
    zsh) rc="${ZDOTDIR:-$HOME}/.zshrc"; line="export PATH=\"${shown}:\$PATH\"" ;;
    bash)
      rc="$HOME/.bashrc"
      # macOS terminals start bash as a login shell, which reads ~/.bash_profile instead.
      if [[ "$(uname -s)" == Darwin || ! -f "$rc" ]] && [[ -f "$HOME/.bash_profile" ]]; then rc="$HOME/.bash_profile"; fi
      line="export PATH=\"${shown}:\$PATH\""
      ;;
    fish) rc="${XDG_CONFIG_HOME:-$HOME/.config}/fish/config.fish"; line="fish_add_path \"${shown}\"" ;;
    *) rc="$HOME/.profile"; line="export PATH=\"${shown}:\$PATH\"" ;;
  esac
  if [[ -f "$rc" ]] && grep -qF "$line" "$rc"; then
    say "${d} is already set up in ${rc}. Open a new terminal to use wf."
    return 0
  fi
  if mkdir -p "$(dirname "$rc")" && printf '\n# Added by the wf installer\n%s\n' "$line" >> "$rc"; then
    say "Added ${d} to your PATH in ${rc}."
    say "Open a new terminal, or run this now:  ${line/\$HOME/$HOME}"
  else
    say "Could not write ${rc}. Add this line to your shell's startup file:  ${line}"
  fi
}

# fetch <url> <file>: https only (proto is relaxed by the test override only).
fetch() { curl -fsSL --proto "$proto" --proto-redir "$proto" --tlsv1.2 --retry 2 -o "$2" "$1"; }

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | awk '{print $1}'
  else die "\`sha256sum\` or \`shasum\` is required"; fi
}

# latest <url>: the newest release version, without the leading v. With the `releases/latest` URL that is the newest full
# release (the API skips pre-releases and drafts); with the release list URL (--pre) it is the highest version in the list.
#   returns 0 with the version, 1 when the API answers but there is no such release (404 or no tags),
#   2 when the API refuses or cannot be reached (rate limit 403/429, other HTTP errors, network failure).
# GITHUB_TOKEN (or GH_TOKEN) is sent as an Authorization header to api.github.com only, and is never printed.
latest() {
  local out code json found token="${GITHUB_TOKEN:-${GH_TOKEN:-}}"
  local -a auth=()
  case "$1" in https://api.github.com/*) [[ -z "$token" ]] || auth=(-H "Authorization: Bearer ${token}") ;; esac
  out="$(curl -sSL --proto "$proto" --proto-redir "$proto" --tlsv1.2 -H 'Accept: application/vnd.github+json' -H 'User-Agent: wf-install' \
    ${auth[@]+"${auth[@]}"} -w '\n%{http_code}' "$1" 2>/dev/null)" || return 2
  code="${out##*$'\n'}"
  json="${out%$'\n'*}"
  case "$code" in
    200) ;;
    404) return 1 ;;
    *) return 2 ;;
  esac
  # Tags look like v1.2.3 or v1.2.3-rc.0; take the highest version, not the most recently created one.
  found="$(printf '%s' "$json" | grep -oE '"tag_name": *"v[0-9][^"]*"' | sed -E 's/.*"v([^"]*)"/\1/' | sort_versions | tail -n 1)" || true
  [[ -n "$found" ]] || return 1
  printf '%s\n' "$found"
}

# latest_from_redirect: the newest full release without the API (no rate limit): https://github.com/<repo>/releases/latest
# answers with a redirect to .../releases/tag/vX.Y.Z. Prints the version without the leading v, or nothing.
latest_from_redirect() {
  local loc tag
  loc="$(curl -sS --proto "$proto" --proto-redir "$proto" --tlsv1.2 -H 'User-Agent: wf-install' -D - -o /dev/null "$web_latest_url" 2>/dev/null)" || return 1
  tag="$(printf '%s\n' "$loc" | tr -d '\r' | awk 'tolower($1) == "location:" { print $2 }' | tail -n 1)"
  tag="${tag##*/tag/}"
  tag="${tag#v}"
  [[ "$tag" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] || return 1
  printf '%s\n' "$tag"
}

# Sorts semver lines ascending; a pre-release sorts before its release (1.3.0-rc.1 < 1.3.0).
sort_versions() {
  # Fields: padded core, final flag (0 pre-release, 1 final), pre-release text, original. Version sort never ranks "~" last.
  awk '{ v = $0; core = v; flag = 1; pre = "-"; i = index(v, "-"); if (i) { core = substr(v, 1, i - 1); pre = substr(v, i + 1); flag = 0 }
         split(core, p, "."); printf "%09d.%09d.%09d %d %s %s\n", p[1], p[2], p[3], flag, pre, v }' | LC_ALL=C sort -k1,1 -k2,2n -k3,3V | awk '{print $4}'
}

main "$@"
