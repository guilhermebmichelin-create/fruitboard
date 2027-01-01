import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const readRootFile = (path) =>
  readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

const escapeRegExp = (value) => value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

const nativeErrors = [
  {
    code: "invalid_request",
    rustVariant: "InvalidRequest",
    message: "The request was not valid.",
  },
  {
    code: "cancelled",
    rustVariant: "Cancelled",
    message: "The operation was cancelled.",
  },
  {
    code: "not_found",
    rustVariant: "NotFound",
    message: "The requested item is no longer available.",
  },
  {
    code: "conflict",
    rustVariant: "Conflict",
    message: "The request could not be completed because its state changed.",
  },
  {
    code: "unavailable",
    rustVariant: "Unavailable",
    message: "The requested service is temporarily unavailable.",
  },
  {
    code: "internal",
    rustVariant: "Internal",
    message: "Fruitboard could not complete the request.",
  },
];

const startupViews = [
  ["home", "Home"],
  ["library", "Library"],
  ["board", "Board"],
  ["preferences", "Preferences"],
];

// The library seam's hand-maintained catalog: every code, message, and
// retryable classification must match `errors.rs` or the client silently
// degrades native errors to `internal`.
const libraryErrors = [
  {
    code: "access_denied",
    rustVariant: "AccessDenied",
    message: "The requested location could not be accessed.",
  },
  {
    code: "unavailable",
    rustVariant: "Unavailable",
    message: "The requested service is temporarily unavailable.",
  },
  {
    code: "unsupported",
    rustVariant: "Unsupported",
    message: "The requested operation is not supported for this location.",
  },
  {
    code: "resource_limit",
    rustVariant: "ResourceLimit",
    message: "The operation exceeded a resource limit.",
  },
  {
    code: "conflict",
    rustVariant: "Conflict",
    message: "The request could not be completed because its state changed.",
  },
  {
    code: "not_found",
    rustVariant: "NotFound",
    message: "The requested item is no longer available.",
  },
  {
    code: "cancelled",
    rustVariant: "Cancelled",
    message: "The operation was cancelled.",
  },
  {
    code: "internal",
    rustVariant: "Internal",
    message: "Fruitboard could not complete the request.",
  },
  {
    code: "invalid_cursor",
    rustVariant: "InvalidCursor",
    message: "The page continuation is not valid; start from the first page.",
  },
  {
    code: "stale_cursor",
    rustVariant: "StaleCursor",
    message: "The list changed; start again from the first page.",
  },
];

test("desktop capability exposes only the allowed local main-window commands", () => {
  const capability = JSON.parse(
    readRootFile("apps/desktop/src-tauri/capabilities/main.json"),
  );
  const permission = readRootFile(
    "apps/desktop/src-tauri/permissions/health.toml",
  );
  const preferencesPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/preferences.toml",
  );
  const scanRootsPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/scan-roots.toml",
  );
  const scanConsolePermission = readRootFile(
    "apps/desktop/src-tauri/permissions/scan-console.toml",
  );
  const boardPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/board.toml",
  );
  const openActionsPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/open-actions.toml",
  );
  const mediaExportsPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/media-exports.toml",
  );
  const mediaAssociationsPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/media-associations.toml",
  );
  const mediaPlaybackPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/media-playback.toml",
  );
  const pluginInventoryPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/plugin-inventory.toml",
  );

  assert.equal(capability.local, true);
  assert.equal(capability.remote, undefined);
  assert.deepEqual(capability.windows, ["main"]);
  assert.deepEqual(capability.permissions, [
    "allow-get-app-health",
    "allow-get-startup-view",
    "allow-set-startup-view",
    "allow-create-backup-now",
    "allow-list-scan-roots",
    "allow-add-scan-root",
    "allow-remove-scan-root",
    "allow-pick-scan-root",
    "allow-set-scan-root-display-name",
    "allow-set-scan-root-enabled",
    "allow-scan-now",
    "allow-cancel-scan",
    "allow-retry-scan",
    "allow-list-scan-statuses",
    "allow-get-library-page",
    "allow-get-project-details",
    "allow-get-plugin-explorer",
    "allow-get-plugin-inventory",
    "allow-refresh-plugin-inventory",
    "allow-cancel-plugin-inventory-refresh",
    "allow-clear-plugin-inventory",
    "allow-add-plugin-search-folder",
    "allow-remove-plugin-search-folder",
    "allow-request-project-analysis",
    "allow-check-saved-samples",
    "allow-cancel-sample-check",
    "allow-enumerate-exports",
    "allow-list-export-candidates",
    "allow-recompute-export-associations",
    "allow-list-export-associations",
    "allow-confirm-export-association",
    "allow-reject-export-association",
    "allow-associate-export-manually",
    "allow-reconfirm-replaced-export",
    "allow-remove-export-association",
    "allow-record-media-read-grant",
    "allow-remove-media-read-grant",
    "allow-mint-media-session",
    "allow-stop-media-session",
    "allow-get-scan-console-state",
    "allow-get-board",
    "allow-list-releases",
    "allow-create-release",
    "allow-rename-release",
    "allow-archive-release",
    "allow-list-release-tracks",
    "allow-add-project-to-release",
    "allow-remove-release-membership",
    "allow-undo-remove-release-membership",
    "allow-reorder-release-tracks",
    "allow-list-release-track-versions",
    "allow-list-release-track-audio",
    "allow-get-project-version-picks",
    "allow-set-project-version-picks",
    "allow-set-release-track-version",
    "allow-set-release-audio-requirement",
    "allow-pick-release-cover",
    "allow-remove-release-cover",
    "allow-get-release-cover-thumbnail",
    "allow-set-project-archived",
    "allow-get-project-detail",
    "allow-set-board-stage",
    "allow-set-board-progress",
    "allow-get-project-note",
    "allow-set-project-note",
    "allow-get-project-note-history",
    "allow-restore-project-note-revision",
    "allow-get-journal",
    "allow-create-journal-entry",
    "allow-update-journal-entry",
    "allow-get-journal-history",
    "allow-delete-journal-entry",
    "allow-restore-journal-entry",
    "allow-purge-journal-entry",
    "allow-remove-journal-revision",
    "allow-list-project-tasks",
    "allow-add-project-task",
    "allow-update-project-task",
    "allow-set-task-completed",
    "allow-delete-project-task",
    "allow-reorder-project-tasks",
    "allow-set-board-fields",
    "allow-set-board-tags",
    "allow-get-project-genre",
    "allow-set-manual-genres",
    "allow-get-project-timeline",
    "allow-get-fl-studio-versions",
    "allow-open-in-fl-studio",
    "allow-open-containing-folder",
    "allow-create-board-stage",
    "allow-rename-board-stage",
    "allow-reorder-board-stages",
    "allow-delete-board-stage",
    "core:event:allow-listen",
    "core:event:allow-unlisten",
  ]);
  assert.match(
    boardPermission,
    /(?:^|\n)identifier = "allow-set-project-archived"\r?\ndescription = [^\r\n]+\r?\ncommands\.allow = \["set_project_archived"\]\s*(?=\[\[permission\]\]|$)/,
  );
  assert.match(permission, /commands\.allow = \["get_app_health"\]/);
  assert.match(
    preferencesPermission,
    /commands\.allow = \["get_startup_view"\]/,
  );
  assert.match(
    preferencesPermission,
    /commands\.allow = \["set_startup_view"\]/,
  );
  assert.match(
    preferencesPermission,
    /commands\.allow = \["create_backup_now"\]/,
  );
  for (const command of [
    "list_scan_roots",
    "add_scan_root",
    "remove_scan_root",
    "pick_scan_root",
    "set_scan_root_display_name",
    "set_scan_root_enabled",
  ]) {
    assert.match(
      scanRootsPermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
    );
  }
  for (const command of [
    "scan_now",
    "cancel_scan",
    "retry_scan",
    "list_scan_statuses",
    "get_library_page",
    "get_project_details",
    "get_plugin_explorer",
    "request_project_analysis",
    "get_scan_console_state",
  ]) {
    assert.match(
      scanConsolePermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
    );
  }
  for (const command of [
    "get_fl_studio_versions",
    "open_in_fl_studio",
    "open_containing_folder",
  ]) {
    assert.match(
      openActionsPermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
    );
  }
  assert.doesNotMatch(
    `${JSON.stringify(capability)}\n${permission}\n${preferencesPermission}\n${scanRootsPermission}\n${scanConsolePermission}\n${boardPermission}\n${openActionsPermission}\n${mediaExportsPermission}\n${mediaAssociationsPermission}\n${mediaPlaybackPermission}\n${pluginInventoryPermission}`,
    /(?:dialog|fs|shell|sql|process|opener):/,
  );
  const samplePermission = readRootFile(
    "apps/desktop/src-tauri/permissions/sample-check.toml",
  );
  for (const command of ["check_saved_samples", "cancel_sample_check"]) {
    assert.match(
      samplePermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
    );
  }
  for (const command of ["enumerate_exports", "list_export_candidates"]) {
    assert.match(
      mediaExportsPermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
    );
  }
  for (const command of [
    "recompute_export_associations",
    "list_export_associations",
    "confirm_export_association",
    "reject_export_association",
    "associate_export_manually",
    "reconfirm_replaced_export",
    "remove_export_association",
  ]) {
    assert.match(
      mediaAssociationsPermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
    );
  }
  assert.doesNotMatch(
    mediaAssociationsPermission,
    /(?:dialog|fs|shell|sql|process|opener):/,
  );
  for (const command of [
    "grant_scan_root_media_read",
    "revoke_scan_root_media_read",
    "create_export_playback_session",
    "stop_export_playback_session",
  ]) {
    assert.match(
      mediaPlaybackPermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
    );
  }
  assert.doesNotMatch(
    mediaPlaybackPermission,
    /(?:dialog|fs|shell|sql|process|opener):/,
  );
  for (const command of [
    "get_plugin_inventory",
    "refresh_plugin_inventory",
    "cancel_plugin_inventory_refresh",
    "clear_plugin_inventory",
    "add_plugin_search_folder",
    "remove_plugin_search_folder",
  ]) {
    assert.match(
      pluginInventoryPermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
    );
    assert.ok(
      capability.permissions.includes(`allow-${command.replaceAll("_", "-")}`),
      `main capability should include only the scoped ${command} permission`,
    );
  }
  assert.doesNotMatch(
    pluginInventoryPermission,
    /(?:dialog|fs|shell|sql|process|opener):/,
  );

  for (const command of [
    "get_board",
    "list_releases",
    "create_release",
    "rename_release",
    "archive_release",
    "list_release_tracks",
    "add_project_to_release",
    "remove_release_membership",
    "undo_remove_release_membership",
    "reorder_release_tracks",
    "list_release_track_versions",
    "list_release_track_audio",
    "get_project_version_picks",
    "set_project_version_picks",
    "set_release_track_version",
    "set_release_audio_requirement",
    "pick_release_cover",
    "remove_release_cover",
    "get_release_cover_thumbnail",
    "set_board_stage",
    "set_board_progress",
    "create_board_stage",
    "rename_board_stage",
    "reorder_board_stages",
    "delete_board_stage",
    "get_project_note",
    "set_project_note",
    "get_project_note_history",
    "restore_project_note_revision",
    "get_journal",
    "create_journal_entry",
    "update_journal_entry",
    "get_journal_history",
    "delete_journal_entry",
    "restore_journal_entry",
    "purge_journal_entry",
    "remove_journal_revision",
    "list_project_tasks",
    "add_project_task",
    "update_project_task",
    "set_task_completed",
    "delete_project_task",
    "reorder_project_tasks",
    "set_board_fields",
    "set_board_tags",
    "get_project_timeline",
  ]) {
    assert.match(
      boardPermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
    );
  }
  for (const newPermission of [
    "allow-get-project-note-history",
    "allow-restore-project-note-revision",
  ]) {
    assert.match(
      boardPermission,
      new RegExp(`identifier = "${newPermission}"`),
    );
  }
  const nativeBoardAdapter = readRootFile("apps/client/src/board/native.ts");
  const nativeBoardCommands = readRootFile(
    "apps/desktop/src-tauri/src/foundation/board.rs",
  );
  const nativeHost = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  const releaseCommands = readRootFile(
    "apps/desktop/src-tauri/src/foundation/releases.rs",
  );
  assert.match(
    releaseCommands,
    /commands\.execute\("set_release_audio_requirement"/,
  );
  assert.match(nativeHost, /fn set_release_audio_requirement\(/);
  assert.match(nativeHost, /\bset_release_audio_requirement,/);
  assert.match(
    readRootFile("apps/client/src/board/nativeReleases.ts"),
    /"set_release_audio_requirement"/,
  );
  for (const command of [
    "get_project_note_history",
    "restore_project_note_revision",
  ]) {
    assert.match(
      nativeBoardCommands,
      new RegExp(`commands\\.execute\\("${command}"`),
    );
    assert.match(nativeHost, new RegExp(`fn ${command}\\(`));
    assert.match(nativeHost, new RegExp(`handle_${command}\\(`));
    assert.match(nativeHost, new RegExp(`\\b${command},`));
    assert.match(nativeBoardAdapter, new RegExp(`"${command}"`));
  }
  assert.doesNotMatch(
    samplePermission,
    /(?:dialog|fs|shell|sql|process|opener):/,
  );
  assert.doesNotMatch(
    JSON.stringify(capability.permissions),
    /core:event:allow-(?:emit|emit-to)/,
  );
});

test("native scan subscriptions have scoped listen and unlisten capabilities", () => {
  const capability = JSON.parse(
    readRootFile("apps/desktop/src-tauri/capabilities/main.json"),
  );
  const tauriAdapter = readRootFile("apps/client/src/platform/tauri.ts");
  const nativeLibraryAdapter = readRootFile(
    "apps/client/src/library/native.ts",
  );

  assert.deepEqual(
    capability.permissions.filter((permission) =>
      permission.startsWith("core:event:"),
    ),
    ["core:event:allow-listen", "core:event:allow-unlisten"],
  );
  assert.match(
    tauriAdapter,
    /import \{ listen \} from "@tauri-apps\/api\/event";/,
  );
  assert.match(tauriAdapter, /listen\(event, \(\) => handler\(\)\)/);
  assert.match(
    nativeLibraryAdapter,
    /transport\.listen\(SCAN_STATUS_CHANGED_EVENT/,
  );
  assert.match(nativeLibraryAdapter, /if \(unlisten !== null\) unlisten\(\)/);
  assert.doesNotMatch(
    JSON.stringify(capability.permissions),
    /(?:core:event:allow-(?:emit|emit-to)|(?:^|:)(?:shell|fs):)/,
  );
});

test("desktop shell loads only local build and development content", () => {
  const config = JSON.parse(
    readRootFile("apps/desktop/src-tauri/tauri.conf.json"),
  );
  const developmentUrl = new URL(config.build.devUrl);

  assert.equal(developmentUrl.hostname, "127.0.0.1");
  assert.equal(config.build.frontendDist, "../../client/dist");
  assert.equal(config.build.removeUnusedCommands, true);
  assert.equal(config.app.withGlobalTauri, false);
  assert.deepEqual(config.app.security.capabilities, ["main"]);
  assert.equal(config.app.security.csp["base-uri"], "'none'");
  assert.equal(config.app.security.csp["frame-ancestors"], "'none'");
  assert.equal(config.app.security.csp["object-src"], "'none'");
  assert.doesNotMatch(
    JSON.stringify(config.app.security.csp)
      .replace("http://ipc.localhost", "")
      .replace("http://fruitboard-media.localhost", ""),
    /https?:\/\//,
  );
  // Issue #506 deliberate addition: exactly the dedicated media protocol
  // origin, nothing else widened.
  assert.equal(
    config.app.security.csp["media-src"],
    "http://fruitboard-media.localhost",
  );
  assert.equal(config.bundle.active, false);
  assert.deepEqual(config.bundle.icon, ["icons/icon.ico"]);
});

test("desktop windows leave HTML5 drag-and-drop enabled for the Board", () => {
  for (const path of [
    "apps/desktop/src-tauri/tauri.conf.json",
    "apps/desktop/src-tauri/tauri.package.conf.json",
  ]) {
    const config = JSON.parse(readRootFile(path));
    assert.ok(config.app.windows.length > 0, path);
    for (const windowConfig of config.app.windows) {
      // Tauri's native webview drag-drop handler replaces WebView2's handler
      // on Windows, which blocks HTML5 drag-and-drop used by Board cards.
      assert.equal(windowConfig.dragDropEnabled, false, path);
    }
  }
});

test("shared client modules do not import Tauri APIs", () => {
  const sharedFiles = [
    "apps/client/src/app/AppIcon.tsx",
    "apps/client/src/app/AppErrorBoundary.tsx",
    "apps/client/src/app/FruitboardApp.tsx",
    "apps/client/src/app/navigation.ts",
    "apps/client/src/app/pages.tsx",
    "apps/client/src/app/router.tsx",
    "apps/client/src/app/StartupRouter.tsx",
    "apps/client/src/app/StartupViewPreference.tsx",
    "apps/client/src/app/ScanRootsManager.tsx",
    "apps/client/src/mount.tsx",
    "apps/client/src/platform/contracts.ts",
    "apps/client/src/platform/fake.ts",
    "packages/ui/src/tokens.css",
  ];

  for (const path of sharedFiles) {
    assert.doesNotMatch(readRootFile(path), /@tauri-apps\//, path);
  }
});

test("media export enumeration runs off the command path", () => {
  const nativeHost = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  assert.match(nativeHost, /async fn enumerate_exports\(/);
  assert.match(
    nativeHost,
    /spawn_blocking\(move \|\| \{?\s*service\.enumerate\(request, now_ms\)/,
  );
  assert.doesNotMatch(
    nativeHost,
    /fn enumerate_exports\([^)]*\)[^{]*\{\s*handle_enumerate_exports/,
  );
});

test("export matcher recomputation runs off the command path", () => {
  const nativeHost = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  assert.match(nativeHost, /async fn recompute_export_associations\(/);
  assert.match(
    nativeHost,
    /spawn_blocking\(move \|\| service\.recompute\(request, now_ms\)/,
  );
  assert.doesNotMatch(
    nativeHost,
    /fn recompute_export_associations\([^)]*\)[^{]*\{\s*handle_recompute_export_associations/,
  );
});

test("default desktop composition enables scanning and analysis and registers its Library commands", () => {
  const manifest = readRootFile("apps/desktop/src-tauri/Cargo.toml");
  const host = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  const capability = JSON.parse(
    readRootFile("apps/desktop/src-tauri/capabilities/main.json"),
  );
  assert.match(manifest, /^default = \["scan-console", "analysis-jobs"\]$/m);
  assert.doesNotMatch(manifest, /^default = .*media-playback/m);
  const handler = host.match(
    /\.invoke_handler\(tauri::generate_handler!\[([\s\S]*?)\]\)/,
  )?.[1];
  assert.ok(handler, "Tauri invoke handler must be present");
  for (const command of [
    "add_scan_root",
    "scan_now",
    "cancel_scan",
    "retry_scan",
    "list_scan_statuses",
    "get_library_page",
    "get_scan_console_state",
  ]) {
    assert.match(handler, new RegExp(`\\b${command}\\s*,`));
    assert.ok(
      capability.permissions.includes(`allow-${command.replaceAll("_", "-")}`),
    );
  }
});

test("plugin inventory commands stay scoped, feature-gated, and off the command path", () => {
  const nativeHost = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  const pluginInventory = readRootFile(
    "apps/desktop/src-tauri/src/foundation/plugin_inventory.rs",
  );
  const pluginInventoryHost = readRootFile(
    "apps/desktop/src-tauri/src/foundation/plugin_inventory/host.rs",
  );
  const pluginInventoryRequest = readRootFile(
    "apps/desktop/src-tauri/src/foundation/plugin_inventory/request.rs",
  );
  const cargoManifest = readRootFile("apps/desktop/src-tauri/Cargo.toml");
  const pluginInventoryPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/plugin-inventory.toml",
  );

  assert.match(nativeHost, /async fn refresh_plugin_inventory\(/);
  assert.match(nativeHost, /spawn_blocking\(move \|\| service\.refresh\(\)\)/);
  assert.doesNotMatch(
    nativeHost,
    /fn refresh_plugin_inventory\([^)]*\)[^{]*\{\s*handle_refresh_plugin_inventory/,
  );
  assert.match(nativeHost, /async fn add_plugin_search_folder\(/);
  assert.match(nativeHost, /preflight_add_plugin_search_folder\(/);
  assert.match(
    nativeHost,
    /spawn_blocking\(move \|\| \{?\s*dialog_app\s*\.dialog\(\)\s*\.file\(\)\s*\.blocking_pick_folder\(\)/,
  );
  assert.doesNotMatch(pluginInventory, /pick_scan_root/);
  assert.doesNotMatch(pluginInventoryHost, /pick_scan_root/);
  assert.match(
    pluginInventoryRequest,
    /struct AddPluginSearchFolderRequest \{\s*schema_version: u64,\s*\}/,
  );
  for (const command of [
    "get_plugin_inventory",
    "cancel_plugin_inventory_refresh",
    "clear_plugin_inventory",
    "remove_plugin_search_folder",
  ]) {
    assert.match(nativeHost, new RegExp(`fn ${command}\\(`));
    assert.match(
      pluginInventory,
      new RegExp(`commands\\.execute\\("${command}"`),
    );
  }
  assert.match(
    pluginInventory,
    /commands\.execute\("add_plugin_search_folder"/,
  );
  assert.match(
    pluginInventory,
    /commands\.execute\("refresh_plugin_inventory"/,
  );
  for (const command of [
    "get_plugin_inventory",
    "refresh_plugin_inventory",
    "cancel_plugin_inventory_refresh",
    "clear_plugin_inventory",
    "add_plugin_search_folder",
    "remove_plugin_search_folder",
  ]) {
    assert.match(
      pluginInventoryPermission,
      new RegExp(`identifier = "allow-${command.replaceAll("_", "-")}"`),
    );
  }
  assert.doesNotMatch(cargoManifest, /^default = \[[^\]]*plugin-inventory/m);
  assert.match(
    cargoManifest,
    /^plugin-inventory = \["dep:fruitboard-plugin-inventory"\]$/m,
  );
  assert.match(
    cargoManifest,
    /fruitboard-plugin-inventory = \{ path = "\.\.\/\.\.\/\.\.\/crates\/plugin-inventory", optional = true \}/,
  );
  assert.doesNotMatch(
    pluginInventoryHost,
    /LoadLibrary|GetProcAddress|std::process|Command::/,
  );
  assert.doesNotMatch(
    pluginInventoryPermission,
    /(?:dialog|fs|shell|sql|process|opener):/,
  );
});

test("media playback capability stays scoped to the dedicated token protocol with no audio write authority", () => {
  const capability = JSON.parse(
    readRootFile("apps/desktop/src-tauri/capabilities/main.json"),
  );
  const config = JSON.parse(
    readRootFile("apps/desktop/src-tauri/tauri.conf.json"),
  );
  const mediaAssociationsPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/media-associations.toml",
  );
  for (const permission of capability.permissions) {
    assert.doesNotMatch(
      permission,
      /allow-(?:play(?:back)?[-_]|stream|asset|opener|write[-_]?audio|rename[-_]?(?:audio|export)|move[-_]?(?:audio|export)|copy[-_]?(?:audio|export)|delete[-_]audio|transcode|grant[-_]media)|(?:dialog|fs|shell|sql|process|opener):/i,
    );
  }
  for (const command of [
    "confirm_export_association",
    "reject_export_association",
    "associate_export_manually",
    "reconfirm_replaced_export",
    "remove_export_association",
  ]) {
    assert.ok(
      capability.permissions.includes(`allow-${command.replaceAll("_", "-")}`),
      `capability should include only the specific ${command} permission`,
    );
  }
  // No Tauri path-glob asset protocol and no file:// authority: playback
  // is delivered only by the dedicated Rust URI-scheme handler, whose
  // exact origin is the sole media-src addition.
  assert.equal(config.app.security.assetProtocol, undefined);
  assert.equal(
    config.app.security.csp["media-src"],
    "http://fruitboard-media.localhost",
  );
  assert.doesNotMatch(
    mediaAssociationsPermission,
    /media-src|assetProtocol|file:\/\/|convertFileSrc|dangerouslySetInnerHTML|play_export|playback_session/,
  );
  const mediaPlaybackPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/media-playback.toml",
  );
  assert.doesNotMatch(
    mediaPlaybackPermission,
    /assetProtocol|file:\/\/|convertFileSrc/,
  );
  assert.doesNotMatch(
    mediaPlaybackPermission,
    /commands\.allow = \["(?:write|move|copy|delete|rename|transcode)/,
  );
  const nativeHost = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  assert.match(nativeHost, /register_uri_scheme_protocol\(/);
  assert.match(nativeHost, /async fn create_export_playback_session\(/);
  assert.match(
    nativeHost,
    /spawn_blocking\(move \|\| service\.create_session\(request, now_ms\)/,
  );
  const clientExports = [
    readRootFile("apps/client/src/exports/ExportAssociationsPanel.tsx"),
    readRootFile("apps/client/src/exports/ExportPlaybackPlayer.tsx"),
    readRootFile("apps/client/src/exports/contracts.ts"),
    readRootFile("apps/client/src/exports/fake.ts"),
  ].join("\n");
  assert.doesNotMatch(clientExports, /dangerouslySetInnerHTML/);
  assert.doesNotMatch(clientExports, /innerHTML|document\.write/);
});

test("desktop version sources stay aligned", () => {
  const clientManifest = JSON.parse(readRootFile("apps/client/package.json"));
  const desktopManifest = JSON.parse(readRootFile("apps/desktop/package.json"));
  const tauriConfig = JSON.parse(
    readRootFile("apps/desktop/src-tauri/tauri.conf.json"),
  );
  const cargoManifest = readRootFile("apps/desktop/src-tauri/Cargo.toml");
  const cargoVersion = cargoManifest.match(/^version = "([^"]+)"$/m)?.[1];

  assert.equal(clientManifest.version, desktopManifest.version);
  assert.equal(desktopManifest.version, tauriConfig.version);
  assert.equal(tauriConfig.version, cargoVersion);
});

test("native command contract stays aligned across Rust and TypeScript", () => {
  const rustCommand = readRootFile(
    "apps/desktop/src-tauri/src/foundation/command.rs",
  );
  const rustErrors = readRootFile(
    "apps/desktop/src-tauri/src/foundation/errors.rs",
  );
  const clientContracts = readRootFile("apps/client/src/platform/contracts.ts");
  const tauriAdapter = readRootFile("apps/client/src/platform/tauri.ts");
  const nativeHost = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  const storage = readRootFile("crates/storage-sqlite/src/lib.rs");
  const journalCommands = readRootFile(
    "apps/desktop/src-tauri/src/foundation/journal.rs",
  );
  const capability = JSON.parse(
    readRootFile("apps/desktop/src-tauri/capabilities/main.json"),
  );
  const boardPermission = readRootFile(
    "apps/desktop/src-tauri/permissions/board.toml",
  );
  const initialMigration = readRootFile(
    "crates/storage-sqlite/migrations/001_local_settings.sql",
  );

  assert.match(rustCommand, /pub const COMMAND_SCHEMA_VERSION: u64 = 1;/);
  assert.match(
    clientContracts,
    /export const NATIVE_COMMAND_SCHEMA_VERSION = 1;/,
  );
  assert.match(tauriAdapter, /schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION/);
  assert.match(
    rustErrors,
    /matches!\(self, Self::Conflict \| Self::Unavailable\)/,
  );
  assert.match(
    clientContracts,
    /new Set<NativeErrorCode>\(\["conflict", "unavailable"\]\)/,
  );
  assert.match(
    nativeHost,
    /serde\(deny_unknown_fields, rename_all = "camelCase"\)/,
  );

  for (const command of [
    "get_app_health",
    "get_startup_view",
    "set_startup_view",
    "list_scan_roots",
    "add_scan_root",
    "remove_scan_root",
    "pick_scan_root",
    "set_scan_root_display_name",
    "set_scan_root_enabled",
  ]) {
    assert.match(nativeHost, new RegExp(`commands\\.execute\\("${command}"`));
    assert.match(tauriAdapter, new RegExp(`"${command}"`));
  }

  // New journal history commands keep the same schema/unknown-field posture
  // and have matching client adapter calls and capability permissions.
  for (const command of [
    "delete_journal_entry",
    "restore_journal_entry",
    "purge_journal_entry",
    "remove_journal_revision",
  ]) {
    assert.match(
      journalCommands,
      new RegExp(`commands\\.execute\\("${command}"`),
      `native journal command handler for ${command}`,
    );
    assert.match(
      nativeHost,
      new RegExp(`\\b${command},`),
      `native command registration for ${command}`,
    );
    assert.match(
      boardPermission,
      new RegExp(`commands\\.allow = \\["${command}"\\]`),
      `board permission for ${command}`,
    );
    assert.ok(
      capability.permissions.includes(`allow-${command.replaceAll("_", "-")}`),
      `main capability for ${command}`,
    );
  }
  assert.match(
    readRootFile("apps/client/src/board/native.ts"),
    /DELETE_JOURNAL_ENTRY_COMMAND = "delete_journal_entry"/,
  );
  assert.match(
    readRootFile("apps/client/src/board/native.ts"),
    /RESTORE_JOURNAL_ENTRY_COMMAND = "restore_journal_entry"/,
  );
  assert.match(
    readRootFile("apps/client/src/board/native.ts"),
    /PURGE_JOURNAL_ENTRY_COMMAND = "purge_journal_entry"/,
  );
  assert.match(
    readRootFile("apps/client/src/board/native.ts"),
    /REMOVE_JOURNAL_REVISION_COMMAND = "remove_journal_revision"/,
  );

  for (const [value, rustVariant] of startupViews) {
    assert.match(
      storage,
      new RegExp(`Self::${rustVariant}\\s*=>\\s*"${value}"`),
    );
    assert.match(clientContracts, new RegExp(`"${value}"`));
    assert.match(initialMigration, new RegExp(`'${value}'`));
  }

  for (const { code, rustVariant, message } of nativeErrors) {
    assert.equal(
      rustVariant.replace(/([a-z])([A-Z])/g, "$1_$2").toLowerCase(),
      code,
    );
    assert.match(
      rustErrors,
      new RegExp(`Self::${rustVariant}\\s*=>\\s*"${escapeRegExp(message)}"`),
      `Rust mapping for ${code}`,
    );
    assert.match(
      clientContracts,
      new RegExp(`${code}:\\s*"${escapeRegExp(message)}"`),
      `TypeScript mapping for ${code}`,
    );
  }
});

test("library error catalog stays aligned with the Rust vocabulary", () => {
  const rustErrors = readRootFile(
    "apps/desktop/src-tauri/src/foundation/errors.rs",
  );
  const nativeLibrary = readRootFile("apps/client/src/library/native.ts");

  for (const { code, rustVariant, message } of libraryErrors) {
    assert.equal(
      rustVariant.replace(/([a-z])([A-Z])/g, "$1_$2").toLowerCase(),
      code,
    );
    assert.match(
      rustErrors,
      new RegExp(`Self::${rustVariant}\\s*=>\\s*"${escapeRegExp(message)}"`),
      `Rust mapping for ${code}`,
    );
    assert.match(
      nativeLibrary,
      new RegExp(`${code}:\\s*"${escapeRegExp(message)}"`),
      `TypeScript library mapping for ${code}`,
    );
  }

  // Retryable classification must match `ErrorCode::retryable`.
  assert.match(
    rustErrors,
    /matches!\(self, Self::Conflict \| Self::Unavailable\)/,
  );
  assert.match(
    nativeLibrary,
    /const LIBRARY_RETRYABLE = new Set<LibraryErrorCode>\(\[\s*"conflict",\s*"unavailable",?\s*\]\)/,
  );

  // The runtime code gate must cover exactly the documented catalog.
  const codesBlock =
    nativeLibrary.match(
      /const LIBRARY_ERROR_CODES = new Set<string>\(\[([\s\S]*?)\]\);/,
    )?.[1] ?? "";
  const declaredCodes = [...codesBlock.matchAll(/"([a-z_]+)"/g)].map(
    ([, declared]) => declared,
  );
  assert.deepEqual(
    [...declaredCodes].sort(),
    libraryErrors.map(({ code }) => code).sort(),
  );

  // Completeness in the other direction: every Rust user-facing message is
  // pinned by one of the two TypeScript catalogs, so adding or rewording a
  // Rust code cannot silently surface as `internal` to the client.
  const rustImpl = rustErrors.slice(
    rustErrors.indexOf("impl ErrorCode"),
    rustErrors.indexOf("pub(crate) enum DiagnosticCode"),
  );
  const rustMappings = [...rustImpl.matchAll(/Self::(\w+) => "([^"]+)"/g)].map(
    ([, variant, mapped]) => [variant, mapped],
  );
  assert.equal(
    rustMappings.length,
    11,
    "the Rust user-facing vocabulary is exactly the 11 documented codes",
  );
  const pinned = new Map();
  for (const { rustVariant, message } of [...nativeErrors, ...libraryErrors]) {
    pinned.set(rustVariant, message);
  }
  for (const [variant, mapped] of rustMappings) {
    assert.equal(
      pinned.get(variant),
      mapped,
      `both TypeScript catalogs must pin the Rust mapping for ${variant}`,
    );
  }
});

test("renderer error hooks do not print untrusted Error objects", () => {
  const mount = readRootFile("apps/client/src/mount.tsx");

  for (const callback of [
    "onCaughtError",
    "onRecoverableError",
    "onUncaughtError",
  ]) {
    assert.match(
      mount,
      new RegExp(`${callback}: containUntrustedRendererDiagnostic`),
    );
  }
  assert.match(mount, /onError=\{containUntrustedRendererDiagnostic\}/);
  assert.doesNotMatch(mount, /console\.(?:debug|error|info|log|warn)/);
});

test("release membership undo is registered and called through its scoped permission", () => {
  const command = "undo_remove_release_membership";
  const permissions = readRootFile(
    "apps/desktop/src-tauri/permissions/board.toml",
  );
  const capability = JSON.parse(
    readRootFile("apps/desktop/src-tauri/capabilities/main.json"),
  );
  const host = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  const handler = readRootFile(
    "apps/desktop/src-tauri/src/foundation/releases.rs",
  );
  assert.match(handler, new RegExp(`commands\\.execute\\("${command}"`));
  assert.match(host, new RegExp(`fn ${command}\\(`));
  assert.match(host, new RegExp(`\\b${command},`));
  assert.match(
    permissions,
    /identifier = "allow-undo-remove-release-membership"\r?\ndescription = [^\r\n]+\r?\ncommands\.allow = \["undo_remove_release_membership"\]/,
  );
  assert.ok(
    capability.permissions.includes("allow-undo-remove-release-membership"),
  );
  assert.match(
    readRootFile("apps/client/src/board/nativeReleases.ts"),
    /"undo_remove_release_membership"/,
  );
});

test("release track audio uses a scoped read-only permission", () => {
  const command = "list_release_track_audio";
  const permissions = readRootFile(
    "apps/desktop/src-tauri/permissions/board.toml",
  );
  const capability = JSON.parse(
    readRootFile("apps/desktop/src-tauri/capabilities/main.json"),
  );
  const host = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  const handler = readRootFile(
    "apps/desktop/src-tauri/src/foundation/releases.rs",
  );
  assert.match(handler, new RegExp(`commands\\.execute\\("${command}"`));
  assert.match(host, new RegExp(`fn ${command}\\(`));
  assert.match(host, new RegExp(`\\b${command},`));
  assert.match(
    permissions,
    /identifier = "allow-list-release-track-audio"\r?\ndescription = [^\r\n]+\r?\ncommands\.allow = \["list_release_track_audio"\]/,
  );
  assert.ok(capability.permissions.includes("allow-list-release-track-audio"));
  assert.match(
    readRootFile("apps/client/src/board/nativeReleases.ts"),
    /"list_release_track_audio"/,
  );
});

test("project version choices use separate scoped desktop permissions", () => {
  const permissions = readRootFile(
    "apps/desktop/src-tauri/permissions/board.toml",
  );
  const capability = JSON.parse(
    readRootFile("apps/desktop/src-tauri/capabilities/main.json"),
  );
  const host = readRootFile("apps/desktop/src-tauri/src/lib.rs");
  const handler = readRootFile(
    "apps/desktop/src-tauri/src/foundation/releases.rs",
  );
  const adapter = readRootFile("apps/client/src/board/nativeReleases.ts");
  for (const action of ["get", "set"]) {
    const command = action + "_project_version_picks";
    const permission = "allow-" + action + "-project-version-picks";
    const section = permissions
      .split("[[permission]]")
      .find((part) => part.includes('identifier = "' + permission + '"'));
    assert.ok(section);
    assert.ok(section.includes('commands.allow = ["' + command + '"]'));
    assert.ok(capability.permissions.includes(permission));
    assert.ok(host.includes("fn " + command + "("));
    assert.ok(host.includes("    " + command + ","));
    assert.ok(handler.includes('commands.execute("' + command + '"'));
    assert.ok(adapter.includes('"' + command + '"'));
  }
});
