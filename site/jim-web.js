var __defProp = Object.defineProperty;
var __export = (target, all) => {
  for (var name in all)
    __defProp(target, name, { get: all[name], enumerable: true });
};

// src/ports/file-preview.ts
var FilePreviewKinds = Object.freeze({
  Loaded: "loaded",
  Binary: "binary",
  Unavailable: "unavailable",
  UnsavedBuffer: "unsaved-buffer"
});
var FILE_PREVIEW_MAX_LINES = 200;

// src/app/workspace/file-preview-syntax.ts
var LINE_SEPARATOR = "\n";
var FIRST_LINE = 0;
var TAB_SPACES = "    ";
var UNSAFE_CONTROLS = /[\p{Cc}\p{Cf}]/gu;
function filePreviewSourceLines(lines) {
  return lines.map((line) => line.replaceAll("	", TAB_SPACES).replace(UNSAFE_CONTROLS, ""));
}
async function highlightFilePreview(path, result, highlighter) {
  if (result.kind !== FilePreviewKinds.Loaded || highlighter == null) return void 0;
  const lines = filePreviewSourceLines(result.lines);
  try {
    const highlight = await highlighter.highlightPreview({ path, text: lines.join(LINE_SEPARATOR), startLine: FIRST_LINE, lineCount: lines.length });
    return highlight.path === path ? highlight : void 0;
  } catch {
    return void 0;
  }
}

// src/ports/file-system.ts
var DIRECTORY_ACTION_OPEN = 1;
var DIRECTORY_ACTION_REFRESH = 2;
var FileEntryKinds = Object.freeze({
  Parent: "parent",
  Directory: "dir",
  File: "file"
});

// src/ports/workspace-focus.ts
var FocusPanes = Object.freeze({ Editor: "editor", Files: "files", Graft: "graft" });

// src/ui/mouse-scroll.ts
var MOUSE_ACTION_SCROLL_UP = "scroll-up";
var MOUSE_ACTION_SCROLL_DOWN = "scroll-down";
var NO_SCROLL_DELTA = 0;
var MIN_BOUND = 0;
var MIN_SIZE = 1;
var INDEX_OFFSET = 1;
var MOUSE_SCROLL_LINE_STEP = 3;
function mouseScrollDeltaRows(msg) {
  if (msg.action === MOUSE_ACTION_SCROLL_UP) {
    return -MOUSE_SCROLL_LINE_STEP;
  }
  if (msg.action === MOUSE_ACTION_SCROLL_DOWN) {
    return MOUSE_SCROLL_LINE_STEP;
  }
  return NO_SCROLL_DELTA;
}
function scrollTextViewport(editor, deltaRows, viewportHeight) {
  const safeHeight = Math.max(MIN_SIZE, viewportHeight);
  const totalRows = Math.max(MIN_SIZE, editor.lines.length);
  const maxScrollRow = Math.max(MIN_BOUND, totalRows - safeHeight);
  const scrollRow = clamp(editor.scrollRow + deltaRows, MIN_BOUND, maxScrollRow);
  const cursorRow = clamp(editor.cursorRow, scrollRow, Math.min(totalRows - INDEX_OFFSET, scrollRow + safeHeight - INDEX_OFFSET));
  const cursorLine = editor.lines[cursorRow] ?? "";
  return {
    ...editor,
    scrollRow,
    cursorRow,
    cursorCol: clamp(editor.cursorCol, MIN_BOUND, cursorLine.length)
  };
}
function scrollIndexByRows(index, total, deltaRows) {
  return clamp(index + deltaRows, MIN_BOUND, Math.max(MIN_BOUND, total - INDEX_OFFSET));
}
function clamp(value, minimum, maximum) {
  return Math.max(minimum, Math.min(value, maximum));
}

// src/app/list-index.ts
var EMPTY_SIZE = 0;
var FIRST_INDEX = 0;
function wrapIndex(index, size) {
  if (size <= EMPTY_SIZE) {
    return FIRST_INDEX;
  }
  return (index % size + size) % size;
}

// src/app/workspace/file-search.ts
var EMPTY_FILE_SEARCH = Object.freeze({ input: "", cursorIndex: 0 });
var PATH_SEPARATOR = "/";
var NO_SELECTION = -1;
function fileSearchState(model) {
  return model.fileSearch ?? EMPTY_FILE_SEARCH;
}
function fileExplorerHasFocus(model) {
  return model.fileDrawerOpen === true && model.focusPane === FocusPanes.Files && model.settingsOpen !== true && model.quitConfirmOpen !== true && model.startupFileModalOpen !== true && model.commandLine?.active !== true;
}
function fileSearchHasFocus(model) {
  return fileExplorerHasFocus(model) && model.fileSearchEditing === true;
}
function fileSearchEntries(model) {
  const query = fileSearchState(model).input.toLowerCase();
  const matches = model.entries.flatMap((entry, index) => {
    if (query.length === 0) return [{ entry, index, matchIndexes: [], matchesQuery: true }];
    if (entry.kind === FileEntryKinds.Parent) return [];
    const path = fuzzyPathMatches(entry.name, query) != null ? entry.name : relativeFilePath(model.workspaceSearchRoot ?? model.workspaceRoot, entry);
    const matches2 = fuzzyPathMatches(path, query);
    if (matches2 == null) return [];
    const nameStart = Array.from(path).length - Array.from(entry.name).length;
    return [{ entry, index, matchesQuery: true, matchIndexes: matches2.filter((offset) => offset >= nameStart).map((offset) => offset - nameStart) }];
  });
  return withTreeAncestors(model, matches);
}
function withTreeAncestors(model, matches) {
  const rows = new Map(matches.map((row) => [row.index, row]));
  const included = new Set(matches.map((row) => row.entry.path));
  for (const match of matches) {
    let parent = model.fileTree?.[match.entry.path]?.parentPath;
    while (parent != null && !included.has(parent)) {
      included.add(parent);
      parent = model.fileTree?.[parent]?.parentPath;
    }
  }
  return model.entries.flatMap((entry, index) => included.has(entry.path) ? [{ ...rows.get(index) ?? { entry, index, matchIndexes: [], matchesQuery: false }, ...model.fileTree?.[entry.path] }] : []);
}
function relativeFilePath(root, entry) {
  const prefix = root?.endsWith(PATH_SEPARATOR) ? root : `${root ?? ""}${PATH_SEPARATOR}`;
  const path = entry.searchPath ?? entry.path ?? entry.name;
  return path.startsWith(prefix) ? path.slice(prefix.length) : entry.name;
}
function fuzzyPathMatches(path, query) {
  const candidate = Array.from(path).flatMap((character, index) => Array.from(character.toLowerCase()).map((value) => ({ value, index })));
  const matches = [];
  let offset = 0;
  for (const character of query) {
    while (offset < candidate.length && candidate[offset]?.value !== character) offset += 1;
    const matched = candidate[offset];
    if (matched == null) return void 0;
    matches.push(matched.index);
    offset += 1;
  }
  return matches;
}
function selectedFileSearchEntry(model) {
  return fileSearchEntries(model).find(({ index }) => index === model.selectedIndex)?.entry;
}
function fileSearchWithInput(model, search) {
  const next = { ...model, fileSearch: search, fileHoveredIndex: void 0 };
  return { ...next, selectedIndex: fileSearchEntries(next).find((row) => row.matchesQuery !== false)?.index ?? NO_SELECTION };
}
function moveFileSearchSelection(model, delta) {
  const entries = fileSearchEntries(model);
  if (entries.length === 0) return model;
  const position = entries.findIndex(({ index }) => index === model.selectedIndex);
  const next = entries[wrapIndex(position + delta, entries.length)];
  return next == null ? model : { ...model, selectedIndex: next.index, fileHoveredIndex: void 0 };
}
function scrollFileSearchSelection(model, delta) {
  const entries = fileSearchEntries(model);
  if (entries.length === 0) return model;
  const position = entries.findIndex(({ index }) => index === model.selectedIndex);
  const next = entries[scrollIndexByRows(position, entries.length, delta)];
  return next == null ? model : { ...model, selectedIndex: next.index, fileHoveredIndex: void 0 };
}

// src/ui/panel-focus.ts
function cycleFocusPane(state) {
  const panes = visibleFocusPanes(state);
  if (panes.length === 0) {
    return state.focusPane;
  }
  const index = panes.indexOf(state.focusPane);
  if (index < 0) {
    return firstVisiblePane(panes);
  }
  return panes[(index + 1) % panes.length] ?? firstVisiblePane(panes);
}
function defaultFocusPane(state) {
  if (state.hasEditor) {
    return FocusPanes.Editor;
  }
  if (state.fileDrawerOpen) {
    return FocusPanes.Files;
  }
  if (state.graftDrawerOpen) {
    return FocusPanes.Graft;
  }
  return FocusPanes.Editor;
}
function hasFocusablePeers(state) {
  return visibleFocusPanes(state).length > 1;
}
function shouldClearPendingNormalOnPaneChange(from, to) {
  return from === FocusPanes.Editor && to !== FocusPanes.Editor;
}
function visibleFocusPanes(state) {
  const panes = [];
  if (state.fileDrawerOpen) {
    panes.push(FocusPanes.Files);
  }
  if (state.hasEditor) {
    panes.push(FocusPanes.Editor);
  }
  if (state.graftDrawerOpen) {
    panes.push(FocusPanes.Graft);
  }
  return panes;
}
function firstVisiblePane(panes) {
  const pane = panes[0];
  if (pane == null) {
    return FocusPanes.Editor;
  }
  return pane;
}

// src/app/workspace/view-mode.ts
var ViewModes = Object.freeze({
  Source: "source",
  Preview: "preview"
});

// src/app/workspace/workspace-materialization.ts
var MATERIALIZED = "materialized";
var UNMATERIALIZED = "unmaterialized";
var NO_PROJECTION = "no-projection";
var WorkspaceMaterializationKinds = Object.freeze({
  Materialized: MATERIALIZED,
  Unmaterialized: UNMATERIALIZED,
  NoProjection: NO_PROJECTION
});

// src/app/workspace/workspace-causal-line-changes.ts
var LINE_CHANGES_AVAILABLE = "available";
var LINE_CHANGES_UNAVAILABLE = "unavailable";
var LINE_CHANGES_SOURCE_IDENTITY = "identity";
var LINE_CHANGES_SOURCE_CAUSAL_OBSERVATION = "causal-observation";
var LINE_CHANGES_REASON_BASIS_UNAVAILABLE = "basis-unavailable";
var LINE_CHANGES_REASON_OBSERVATION_PENDING = "observation-pending";
var LINE_CHANGES_REASON_OBSERVATION_OBSTRUCTED = "observation-obstructed";
var LINE_CHANGES_REASON_EVIDENCE_MISMATCH = "evidence-mismatch";
var LINE_CHANGES_IDENTITY_OBSERVER_VERSION = "jedit-causal-line-diff-identity-v1";
var WorkspaceBufferCausalLineChangeKinds = Object.freeze({
  Available: LINE_CHANGES_AVAILABLE,
  Unavailable: LINE_CHANGES_UNAVAILABLE
});
var WorkspaceBufferCausalLineChangeSources = Object.freeze({
  Identity: LINE_CHANGES_SOURCE_IDENTITY,
  CausalObservation: LINE_CHANGES_SOURCE_CAUSAL_OBSERVATION
});
var WorkspaceBufferCausalLineChangeUnavailableReasons = Object.freeze({
  BasisUnavailable: LINE_CHANGES_REASON_BASIS_UNAVAILABLE,
  ObservationPending: LINE_CHANGES_REASON_OBSERVATION_PENDING,
  ObservationObstructed: LINE_CHANGES_REASON_OBSERVATION_OBSTRUCTED,
  EvidenceMismatch: LINE_CHANGES_REASON_EVIDENCE_MISMATCH
});
function workspaceBufferCausalLineChangesFromReading(reading) {
  return {
    kind: LINE_CHANGES_AVAILABLE,
    source: LINE_CHANGES_SOURCE_CAUSAL_OBSERVATION,
    basisHeadId: reading.basisHeadId,
    nextHeadId: reading.nextHeadId,
    insertedLineCount: reading.insertedLineCount,
    deletedLineCount: reading.deletedLineCount,
    tickReceiptIds: [...reading.tickReceiptIds],
    rewriteIds: [...reading.rewriteIds],
    diffIds: [...reading.diffIds],
    markers: reading.markers.map((marker) => ({
      ...marker,
      tickReceiptIds: [...marker.tickReceiptIds],
      rewriteIds: [...marker.rewriteIds],
      diffIds: [...marker.diffIds]
    })),
    deletions: reading.deletions.map((deletion) => ({
      ...deletion,
      tickReceiptIds: [...deletion.tickReceiptIds],
      rewriteIds: [...deletion.rewriteIds],
      diffIds: [...deletion.diffIds]
    })),
    observerVersion: reading.observerVersion
  };
}
function unavailableWorkspaceBufferCausalLineChanges(reason, options = {}) {
  return {
    kind: LINE_CHANGES_UNAVAILABLE,
    reason,
    ...nonEmptyId(options.basisHeadId) == null ? {} : { basisHeadId: options.basisHeadId },
    ...nonEmptyId(options.nextHeadId) == null ? {} : { nextHeadId: options.nextHeadId },
    ...options.message == null || options.message.length === 0 ? {} : { message: options.message }
  };
}
function initialWorkspaceBufferCausalLineChanges(currentHeadId, fileBasisHeadId) {
  return currentHeadId != null && currentHeadId === fileBasisHeadId ? identityWorkspaceBufferCausalLineChanges(currentHeadId) : unavailableWorkspaceBufferCausalLineChanges(
    LINE_CHANGES_REASON_BASIS_UNAVAILABLE,
    { basisHeadId: fileBasisHeadId, nextHeadId: currentHeadId }
  );
}
function identityWorkspaceBufferCausalLineChanges(headId) {
  return {
    kind: LINE_CHANGES_AVAILABLE,
    source: LINE_CHANGES_SOURCE_IDENTITY,
    basisHeadId: headId,
    nextHeadId: headId,
    insertedLineCount: 0,
    deletedLineCount: 0,
    tickReceiptIds: [],
    rewriteIds: [],
    diffIds: [],
    markers: [],
    deletions: [],
    observerVersion: LINE_CHANGES_IDENTITY_OBSERVER_VERSION
  };
}
function workspaceBufferCausalLineChangesForTransition(expectedBasisHeadId, nextHeadId, lineChanges) {
  if (lineChanges == null) {
    return unavailableWorkspaceBufferCausalLineChanges(
      LINE_CHANGES_REASON_OBSERVATION_OBSTRUCTED,
      { basisHeadId: expectedBasisHeadId, nextHeadId }
    );
  }
  if (lineChanges.kind === LINE_CHANGES_UNAVAILABLE) {
    return lineChanges;
  }
  if (lineChanges.nextHeadId !== nextHeadId || lineChanges.basisHeadId !== expectedBasisHeadId) {
    return unavailableWorkspaceBufferCausalLineChanges(
      LINE_CHANGES_REASON_EVIDENCE_MISMATCH,
      { basisHeadId: expectedBasisHeadId, nextHeadId }
    );
  }
  return {
    ...lineChanges,
    tickReceiptIds: [...lineChanges.tickReceiptIds],
    rewriteIds: [...lineChanges.rewriteIds],
    diffIds: [...lineChanges.diffIds],
    markers: lineChanges.markers.map((marker) => ({
      ...marker,
      tickReceiptIds: [...marker.tickReceiptIds],
      rewriteIds: [...marker.rewriteIds],
      diffIds: [...marker.diffIds]
    })),
    deletions: lineChanges.deletions.map((deletion) => ({
      ...deletion,
      tickReceiptIds: [...deletion.tickReceiptIds],
      rewriteIds: [...deletion.rewriteIds],
      diffIds: [...deletion.diffIds]
    }))
  };
}
function nonEmptyId(value) {
  return value == null || value.trim().length === 0 ? void 0 : value;
}

// src/app/workspace/workspace-buffer-durability.ts
var INTENT_IDLE = "idle";
var INTENT_PENDING = "pending";
var CAUSAL_UNAVAILABLE = "unavailable";
var CAUSAL_ADMITTED = "admitted";
var FILE_UNKNOWN = "unknown";
var FILE_MISSING = "missing";
var FILE_SAVED = "saved";
var FILE_DIRTY_CLEAN = "clean";
var FILE_DIRTY_DIRTY = "dirty";
var FILE_DIRTY_UNAVAILABLE = "unavailable";
var FILE_DIRTY_REASON_CAUSAL_HEAD_UNAVAILABLE = "causal-head-unavailable";
var FILE_DIRTY_REASON_FILE_BASIS_UNAVAILABLE = "file-basis-unavailable";
var LOCAL_GIT_UNKNOWN = "unknown";
var LOCAL_GIT_UNCOMMITTED = "uncommitted";
var LOCAL_GIT_COMMITTED = "committed";
var REMOTE_GIT_UNKNOWN = "unknown";
var REMOTE_GIT_UNPUBLISHED = "unpublished";
var REMOTE_GIT_DURABLE = "durable";
var HOST_BASIS_MISSING = "missing";
var INTENT_STATUS_PREDICTED = "predicted";
var INTENT_STATUS_SUBMITTED = "submitted";
var INTENT_STATUS_ADMITTED = "admitted";
var INTENT_STATUS_REBASED = "rebased";
var INTENT_STATUS_BLOCKED = "blocked";
var INTENT_STATUS_OBSTRUCTED = "obstructed";
var INTENT_STATUS_SUPERSEDED = "superseded";
var INTENT_STATUS_ABANDONED = "abandoned";
var PENDING_COMMAND_KIND_VIM = "vim";
var PENDING_COMMAND_KIND_UNDO = "undo";
var PENDING_COMMAND_KIND_REDO = "redo";
var WorkspaceBufferIntentDurabilityKinds = Object.freeze({
  Idle: INTENT_IDLE,
  Pending: INTENT_PENDING
});
var WorkspaceBufferCausalDurabilityKinds = Object.freeze({
  Unavailable: CAUSAL_UNAVAILABLE,
  Admitted: CAUSAL_ADMITTED
});
var WorkspaceBufferFileDurabilityKinds = Object.freeze({
  Unknown: FILE_UNKNOWN,
  Missing: FILE_MISSING,
  Saved: FILE_SAVED
});
var WorkspaceBufferFileDirtyKinds = Object.freeze({
  Clean: FILE_DIRTY_CLEAN,
  Dirty: FILE_DIRTY_DIRTY,
  Unavailable: FILE_DIRTY_UNAVAILABLE
});
var WorkspaceBufferLocalGitDurabilityKinds = Object.freeze({
  Unknown: LOCAL_GIT_UNKNOWN,
  Uncommitted: LOCAL_GIT_UNCOMMITTED,
  Committed: LOCAL_GIT_COMMITTED
});
var WorkspaceBufferRemoteGitDurabilityKinds = Object.freeze({
  Unknown: REMOTE_GIT_UNKNOWN,
  Unpublished: REMOTE_GIT_UNPUBLISHED,
  Durable: REMOTE_GIT_DURABLE
});
var WorkspaceTextIntentStatuses = Object.freeze({
  Predicted: INTENT_STATUS_PREDICTED,
  Submitted: INTENT_STATUS_SUBMITTED,
  Admitted: INTENT_STATUS_ADMITTED,
  Rebased: INTENT_STATUS_REBASED,
  Blocked: INTENT_STATUS_BLOCKED,
  Obstructed: INTENT_STATUS_OBSTRUCTED,
  Superseded: INTENT_STATUS_SUPERSEDED,
  Abandoned: INTENT_STATUS_ABANDONED
});
var WorkspaceTextPendingCommandKinds = Object.freeze({
  Vim: PENDING_COMMAND_KIND_VIM,
  Undo: PENDING_COMMAND_KIND_UNDO,
  Redo: PENDING_COMMAND_KIND_REDO
});
function openedWorkspaceBufferDurability(options) {
  const basisHeadId = nonEmptyId2(options.basisHeadId);
  const importHeadId = nonEmptyId2(options.importHeadId);
  const file = openedFileDurability(options, importHeadId);
  return {
    intent: idleIntent(),
    causal: basisHeadId == null ? { kind: CAUSAL_UNAVAILABLE } : { kind: CAUSAL_ADMITTED, headId: basisHeadId },
    importBasisHeadId: importHeadId ?? basisHeadId,
    file,
    localGit: { kind: LOCAL_GIT_UNKNOWN },
    remoteGit: { kind: REMOTE_GIT_UNKNOWN },
    lineChanges: initialWorkspaceBufferCausalLineChanges(
      basisHeadId,
      workspaceBufferFileBasisHeadId(file)
    )
  };
}
function workspaceBufferDurabilityWithPendingIntent(durability, clientSeq, status, commandKind) {
  return {
    ...durability,
    intent: {
      kind: INTENT_PENDING,
      clientSeq,
      status,
      commandKind
    }
  };
}
function workspaceBufferDurabilityWithAdmittedTransition(durability, transition, lineChanges, expectedBasisHeadId = workspaceBufferFileBasisHeadId(durability.file)) {
  return {
    ...durability,
    intent: idleIntent(),
    causal: transition == null ? durability.causal : {
      kind: CAUSAL_ADMITTED,
      headId: transition.nextHeadId,
      receiptId: transition.receiptId,
      admittedTickId: transition.admittedTickId
    },
    lineChanges: transition == null ? durability.lineChanges : workspaceBufferCausalLineChangesForTransition(
      expectedBasisHeadId,
      transition.nextHeadId,
      lineChanges
    )
  };
}
function workspaceBufferDurabilityWithCausalLineChanges(durability, expectedBasisHeadId, nextHeadId, lineChanges) {
  return {
    ...durability,
    lineChanges: workspaceBufferCausalLineChangesForTransition(
      expectedBasisHeadId,
      nextHeadId,
      lineChanges
    )
  };
}
function workspaceBufferDurabilityWithPendingStatus(durability, clientSeq, status) {
  const resolvedClientSeq = durability.intent.kind === INTENT_PENDING ? durability.intent.clientSeq : clientSeq;
  if (resolvedClientSeq == null) {
    return durability;
  }
  const commandKind = durability.intent.kind === INTENT_PENDING ? durability.intent.commandKind : void 0;
  return workspaceBufferDurabilityWithPendingIntent(
    durability,
    resolvedClientSeq,
    status,
    commandKind
  );
}
function workspaceBufferDurabilityWithCheckpoint(durability, checkpointId, basisHeadId) {
  const validCheckpointId = nonEmptyId2(checkpointId);
  const validBasisHeadId = nonEmptyId2(basisHeadId);
  if (validCheckpointId == null || validBasisHeadId == null) {
    return durability;
  }
  const lastCheckpoint = {
    checkpointId: validCheckpointId,
    basisHeadId: validBasisHeadId
  };
  return {
    ...durability,
    lastCheckpoint,
    file: durability.file.kind === FILE_SAVED && durability.file.basisHeadId === validBasisHeadId ? { ...durability.file, checkpointId: validCheckpointId } : durability.file
  };
}
function workspaceBufferDurabilityWithExport(durability, exportReadingId, basisHeadId, hostFingerprint) {
  const validReadingId = nonEmptyId2(exportReadingId);
  const validBasisHeadId = nonEmptyId2(basisHeadId);
  if (validReadingId == null || validBasisHeadId == null) {
    return durability;
  }
  const checkpointId = durability.lastCheckpoint?.basisHeadId === validBasisHeadId ? durability.lastCheckpoint.checkpointId : void 0;
  return {
    ...durability,
    file: {
      kind: FILE_SAVED,
      basisHeadId: validBasisHeadId,
      hostFingerprint,
      exportReadingId: validReadingId,
      checkpointId
    },
    lineChanges: initialWorkspaceBufferCausalLineChanges(
      durability.causal.kind === CAUSAL_ADMITTED ? durability.causal.headId : void 0,
      validBasisHeadId
    )
  };
}
function workspaceBufferFileDirtyReading(durability) {
  if (durability.causal.kind !== CAUSAL_ADMITTED) {
    return {
      kind: FILE_DIRTY_UNAVAILABLE,
      reason: FILE_DIRTY_REASON_CAUSAL_HEAD_UNAVAILABLE
    };
  }
  if (durability.file.kind === FILE_UNKNOWN || durability.file.basisHeadId == null) {
    return {
      kind: FILE_DIRTY_UNAVAILABLE,
      reason: FILE_DIRTY_REASON_FILE_BASIS_UNAVAILABLE
    };
  }
  const fileBasisHeadId = durability.file.basisHeadId;
  return {
    kind: durability.causal.headId === fileBasisHeadId ? FILE_DIRTY_CLEAN : FILE_DIRTY_DIRTY,
    currentHeadId: durability.causal.headId,
    fileBasisHeadId,
    fileKind: durability.file.kind
  };
}
function workspaceBufferFileDirty(durability) {
  const reading = workspaceBufferFileDirtyReading(durability);
  return reading.kind === FILE_DIRTY_UNAVAILABLE ? void 0 : reading.kind === FILE_DIRTY_DIRTY;
}
function openedFileDurability(options, importHeadId) {
  if (options.hostBasis === HOST_BASIS_MISSING) {
    return {
      kind: FILE_MISSING,
      basisHeadId: nonEmptyId2(options.hostAbsenceBasisHeadId)
    };
  }
  if (options.materialization === WorkspaceMaterializationKinds.Materialized && importHeadId != null) {
    return {
      kind: FILE_SAVED,
      basisHeadId: importHeadId,
      hostFingerprint: options.hostFingerprint
    };
  }
  return { kind: FILE_UNKNOWN };
}
function workspaceBufferFileBasisHeadId(file) {
  return file.kind === FILE_UNKNOWN ? void 0 : nonEmptyId2(file.basisHeadId);
}
function idleIntent() {
  return { kind: INTENT_IDLE };
}
function nonEmptyId2(value) {
  return value == null || value.trim().length === 0 ? void 0 : value;
}

// src/app/workspace/editor/mode.ts
var EditorModes = Object.freeze({
  Normal: "normal",
  Insert: "insert"
});
var PendingNormals = Object.freeze({
  Change: "c",
  Delete: "d",
  GoTo: "g",
  Yank: "y"
});
var PendingOperators = Object.freeze({
  Change: "change",
  Delete: "delete",
  Yank: "yank"
});

// src/app/workspace/workspace-text-reading-cache.ts
var FIRST_LINE2 = 0;
var FIRST_COLUMN = 0;
var EMPTY_LINE = "";
var POSTURE_NO_TEXT = "no-text";
var POSTURE_PENDING_OPEN = "pending-open";
var POSTURE_OPEN_NO_READING = "open-no-reading";
var POSTURE_CLEAN = "clean";
var POSTURE_DIRTY = "dirty";
var POSTURE_CHECKPOINTED = "checkpointed";
var POSTURE_EXPORTED = "exported";
var POSTURE_OBSTRUCTED = "obstructed";
var COVERAGE_FULL = "full";
var COVERAGE_WINDOW = "window";
var FULL_READING_START_LINE = 0;
var WorkspaceTextReadingPostures = Object.freeze({
  NoText: POSTURE_NO_TEXT,
  PendingOpen: POSTURE_PENDING_OPEN,
  OpenNoReading: POSTURE_OPEN_NO_READING,
  Clean: POSTURE_CLEAN,
  Dirty: POSTURE_DIRTY,
  Checkpointed: POSTURE_CHECKPOINTED,
  Exported: POSTURE_EXPORTED,
  Obstructed: POSTURE_OBSTRUCTED
});
var WorkspaceTextReadingCoverages = Object.freeze({
  Full: COVERAGE_FULL,
  Window: COVERAGE_WINDOW
});
function editorFromWorkspaceTextLines(projection) {
  const lines = projection.lines.length === 0 ? [EMPTY_LINE] : projection.lines;
  return {
    path: projection.filePath,
    lines,
    cursorRow: editorCursorRow(projection, lines),
    cursorCol: projection.existing?.cursorCol ?? FIRST_COLUMN,
    scrollRow: projection.existing?.scrollRow ?? FIRST_LINE2,
    scrollCol: projection.existing?.scrollCol ?? FIRST_COLUMN,
    dirty: projection.dirty,
    readOnly: projection.readOnly,
    mode: projection.existing?.mode ?? EditorModes.Normal,
    pendingNormal: projection.existing?.pendingNormal,
    pendingVimKeys: void 0,
    register: projection.existing?.register,
    registers: projection.existing?.registers,
    lastVimEdit: projection.existing?.lastVimEdit,
    marks: projection.existing?.marks,
    lastSearch: projection.existing?.lastSearch
  };
}
function editorFromFullWorkspaceTextReadingCache(projection) {
  return editorFromWorkspaceTextLines({
    ...projection,
    lines: projection.cache.lines
  });
}
function canReadingReplaceWholeEditor(cache) {
  return cache?.coverage === COVERAGE_FULL;
}
function workspaceModelWithTextAuthorityEditor(model, textAuthority) {
  return {
    ...model,
    textAuthority,
    editor: editorForTextAuthority(model, textAuthority)
  };
}
function workspaceTextReadingCoverage(options) {
  return isFullCoverage(options) ? COVERAGE_FULL : COVERAGE_WINDOW;
}
function workspaceTextReadingCachePosture(options) {
  if (options.kind === POSTURE_NO_TEXT) {
    return POSTURE_NO_TEXT;
  }
  if (options.kind === POSTURE_PENDING_OPEN) {
    return POSTURE_PENDING_OPEN;
  }
  if (options.kind === POSTURE_OBSTRUCTED) {
    return POSTURE_OBSTRUCTED;
  }
  if (options.cache == null) {
    return POSTURE_OPEN_NO_READING;
  }
  if (options.dirty === true) {
    return POSTURE_DIRTY;
  }
  if (options.lastCheckpointId != null) {
    return POSTURE_CHECKPOINTED;
  }
  return options.lastExportReadingId != null ? POSTURE_EXPORTED : POSTURE_CLEAN;
}
function editorCursorRow(projection, lines) {
  return clampLine(projection.existing?.cursorRow ?? FIRST_LINE2, lines);
}
function editorForTextAuthority(model, authority) {
  if (canReadingReplaceWholeEditor(authority.cache)) {
    return editorFromFullWorkspaceTextReadingCache({ ...authority, cache: authority.cache, existing: model.editor });
  }
  if (model.editor == null) {
    return void 0;
  }
  return {
    ...model.editor,
    path: authority.filePath,
    dirty: authority.dirty,
    readOnly: authority.readOnly
  };
}
function clampLine(row, lines) {
  return Math.max(FIRST_LINE2, Math.min(row, Math.max(FIRST_LINE2, lines.length - 1)));
}
function isFullCoverage(options) {
  return options.startLine === FULL_READING_START_LINE && options.hasMoreBefore !== true && options.hasMoreAfter !== true && options.truncated !== true && options.returnedLineCount === options.totalLineCount;
}

// src/domain/graph-rope-types.ts
var BYTE_OFFSET_COORDINATE_KIND = "utf8-byte-offset";
var UTF16_OFFSET_COORDINATE_KIND = "utf16-code-unit-offset";
var ZERO_BASED_LINE_INDEX_KIND = "zero-based-line-index";
var COORDINATE_VALIDATION_ERROR_INVALID_COORDINATE = "invalid-coordinate";
var ROPE_CHECKPOINT_REASON_MANUAL_SAVE = "manual-save";
var ROPE_CHECKPOINT_REASON_AUTOSAVE = "autosave";
var ROPE_CHECKPOINT_REASON_RETENTION_BOUNDARY = "retention-boundary";
var ROPE_CHECKPOINT_REASON_EXPORT = "export";
var ROPE_CHECKPOINT_REASON_IMPORT = "import";
var ROPE_CHECKPOINT_REASONS = Object.freeze([
  ROPE_CHECKPOINT_REASON_MANUAL_SAVE,
  ROPE_CHECKPOINT_REASON_AUTOSAVE,
  ROPE_CHECKPOINT_REASON_RETENTION_BOUNDARY,
  ROPE_CHECKPOINT_REASON_EXPORT,
  ROPE_CHECKPOINT_REASON_IMPORT
]);

// src/domain/graph-rope-coordinates.ts
var ZERO_VALUE = 0;
var ORDER_BEFORE = -1;
var ORDER_EQUAL = 0;
var ORDER_AFTER = 1;
var CARRIAGE_RETURN = "\r";
var LINE_FEED = "\n";
var HIGH_SURROGATE_START = 55296;
var HIGH_SURROGATE_END = 56319;
var LOW_SURROGATE_START = 56320;
var LOW_SURROGATE_END = 57343;
var UTF8_ENCODER = new TextEncoder();
var UTF8_DECODER = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
function makeByteOffset(value) {
  if (!isNonNegativeInteger(value)) {
    return invalidCoordinate();
  }
  return { ok: true, value: { kind: BYTE_OFFSET_COORDINATE_KIND, value } };
}
function makeUtf16Offset(value) {
  if (!isNonNegativeInteger(value)) {
    return invalidCoordinate();
  }
  return { ok: true, value: { kind: UTF16_OFFSET_COORDINATE_KIND, value } };
}
function makeZeroBasedLineIndex(value) {
  if (!isNonNegativeInteger(value)) {
    return invalidCoordinate();
  }
  return { ok: true, value: { kind: ZERO_BASED_LINE_INDEX_KIND, value } };
}
function makeLineColumn(line, columnUtf16) {
  return { line, columnUtf16 };
}
function makeTextByteRange(startByte, endByte) {
  if (startByte.value > endByte.value) {
    return invalidCoordinate();
  }
  return { ok: true, value: { startByte, endByte } };
}
function byteOffsetFromUtf16Offset(text, utf16Offset) {
  if (!isValidUtf16Boundary(text, utf16Offset)) {
    return invalidCoordinate();
  }
  return makeByteOffset(UTF8_ENCODER.encode(text.slice(ZERO_VALUE, utf16Offset.value)).length);
}
function utf16OffsetFromLineColumn(text, lineColumn) {
  if (lineColumn.line.kind !== ZERO_BASED_LINE_INDEX_KIND || lineColumn.columnUtf16.kind !== UTF16_OFFSET_COORDINATE_KIND) {
    return invalidCoordinate();
  }
  const line = textLines(text)[lineColumn.line.value];
  if (line == null || !isNonNegativeInteger(lineColumn.columnUtf16.value)) {
    return invalidCoordinate();
  }
  const utf16Value = line.startUtf16 + lineColumn.columnUtf16.value;
  if (utf16Value > line.contentEndUtf16) {
    return invalidCoordinate();
  }
  const utf16Offset = makeUtf16Offset(utf16Value);
  return utf16Offset.ok && isValidUtf16Boundary(text, utf16Offset.value) ? utf16Offset : invalidCoordinate();
}
function byteOffsetFromLineColumn(text, lineColumn) {
  const utf16Offset = utf16OffsetFromLineColumn(text, lineColumn);
  return utf16Offset.ok ? byteOffsetFromUtf16Offset(text, utf16Offset.value) : invalidCoordinate();
}
function compareByteOffsets(left, right) {
  if (left.value < right.value) {
    return ORDER_BEFORE;
  }
  if (left.value > right.value) {
    return ORDER_AFTER;
  }
  return ORDER_EQUAL;
}
function byteOffsetsEqual(left, right) {
  return compareByteOffsets(left, right) === ORDER_EQUAL;
}
function isNonNegativeInteger(value) {
  return Number.isInteger(value) && value >= ZERO_VALUE;
}
function isValidUtf16Boundary(text, offset) {
  if (offset.kind !== UTF16_OFFSET_COORDINATE_KIND || !isNonNegativeInteger(offset.value) || offset.value > text.length) {
    return false;
  }
  if (offset.value === ZERO_VALUE || offset.value === text.length) {
    return true;
  }
  return !isHighSurrogate(text.charCodeAt(offset.value - 1)) || !isLowSurrogate(text.charCodeAt(offset.value));
}
function isHighSurrogate(value) {
  return value >= HIGH_SURROGATE_START && value <= HIGH_SURROGATE_END;
}
function isLowSurrogate(value) {
  return value >= LOW_SURROGATE_START && value <= LOW_SURROGATE_END;
}
function textLines(text) {
  const lines = [];
  let lineStart = ZERO_VALUE;
  let index = ZERO_VALUE;
  while (index < text.length) {
    const character = text[index];
    if (character !== CARRIAGE_RETURN && character !== LINE_FEED) {
      index += 1;
      continue;
    }
    const breakLength = character === CARRIAGE_RETURN && text[index + 1] === LINE_FEED ? 2 : 1;
    lines.push({ startUtf16: lineStart, contentEndUtf16: index });
    index += breakLength;
    lineStart = index;
  }
  lines.push({ startUtf16: lineStart, contentEndUtf16: text.length });
  return lines;
}
function invalidCoordinate() {
  return { ok: false, code: COORDINATE_VALIDATION_ERROR_INVALID_COORDINATE };
}

// src/ports/jedit-text-window-materialization.ts
var JEDIT_TEXT_WINDOW_MATERIALIZATION_SCHEMA_VERSION = 1;
var JEDIT_TEXT_WINDOW_MATERIALIZER_VERSION = "jedit.text-window.materializer.v1";
var JEDIT_TEXT_WINDOW_MATERIALIZATION_COMPLETENESS_COMPLETE = "complete";

// src/app/jedit-text-window-materialization-cache.ts
var ZERO_VALUE2 = 0;
var UTF8_ENCODER2 = new TextEncoder();
var MATERIALIZATION_POLICY = Object.freeze({
  authority: "disposable-projection",
  basis: "requested-jim-rope-head",
  completeness: JEDIT_TEXT_WINDOW_MATERIALIZATION_COMPLETENESS_COMPLETE,
  coverage: "exact-utf8-byte-range",
  frontier: "request-namespace-not-echo-evidence",
  support: "contained-in-projection-range"
});
function jeditTextWindowMaterializationProvenanceMatchesProjection(provenance, projection) {
  return provenance != null && materializationKeyIsCurrent(provenance.key) && provenance.completeness === JEDIT_TEXT_WINDOW_MATERIALIZATION_COMPLETENESS_COMPLETE && provenance.materializedProjectionBytes === UTF8_ENCODER2.encode(projection.text).length && provenance.materializedProjectionBytes === byteRangeLength(provenance.key.coverage) && projectionMatchesKey(projection, provenance.key);
}
function materializationKeyIsCurrent(key) {
  return key.schemaVersion === JEDIT_TEXT_WINDOW_MATERIALIZATION_SCHEMA_VERSION && key.materializerVersion === JEDIT_TEXT_WINDOW_MATERIALIZER_VERSION && key.observerPlanId.length > ZERO_VALUE2 && key.policyDigest.length > ZERO_VALUE2 && key.coordinateDigest.length > ZERO_VALUE2 && key.cacheKeyDigest.length > ZERO_VALUE2;
}
function projectionMatchesKey(projection, key) {
  return projection.basisHeadId === key.basis.headId && projection.basis.worldlineId === key.basis.worldlineId && projection.basis.headId === key.basis.headId && projection.byteRange.startByte === key.coverage.startByte.value && projection.byteRange.endByte === key.coverage.endByte.value;
}
function byteRangeLength(range) {
  return range.endByte.value - range.startByte.value;
}

// src/app/workspace/workspace-text-observed-reading.ts
var FIRST_READING_LINE = 0;
var UTF8_ENCODER3 = new TextEncoder();
function readingCache(bufferId, reading) {
  const returnedLineCount = reading.lines.length;
  const startLine = readingStartLine(reading);
  const totalLineCount = reading.totalLineCount ?? Math.max(reading.lineCount, startLine + returnedLineCount);
  const hasMoreBefore = reading.hasMoreBefore ?? startLine > FIRST_READING_LINE;
  const hasMoreAfter = reading.hasMoreAfter ?? startLine + returnedLineCount < totalLineCount;
  return {
    bufferId,
    readingId: reading.readingId,
    textBasis: reading.textBasis,
    projection: validatedProjection(reading),
    materialization: reading.materialization,
    lines: reading.lines.map((line) => line.text),
    coverage: workspaceTextReadingCoverage({
      startLine,
      returnedLineCount,
      totalLineCount,
      hasMoreBefore,
      hasMoreAfter,
      truncated: reading.truncated
    }),
    lineCount: totalLineCount,
    startLine,
    returnedLineCount,
    totalLineCount,
    hasMoreBefore,
    hasMoreAfter,
    cursorLine: reading.cursorLine,
    viewportLineCount: reading.viewportLineCount,
    truncated: reading.truncated
  };
}
function validatedProjection(reading) {
  if (reading.projection == null) {
    return void 0;
  }
  const lines = reading.lines.map((line) => line.text);
  if (!workspaceTextProjectionMatchesLines(reading.projection, lines) || !jeditTextWindowMaterializationProvenanceMatchesProjection(
    reading.materialization,
    reading.projection
  )) {
    throw new WorkspaceTextProjectionError();
  }
  return reading.projection;
}
function workspaceTextProjectionMatchesLines(projection, lines) {
  return projection.text === lines.join("\n") && validProjectionRange(projection) && projection.support.every((support) => supportWithinProjection(support.byteRange, projection.byteRange));
}
function validProjectionRange(projection) {
  const { startByte, endByte } = projection.byteRange;
  return projection.basisHeadId.length > 0 && Number.isInteger(startByte) && Number.isInteger(endByte) && startByte >= FIRST_READING_LINE && startByte <= endByte && UTF8_ENCODER3.encode(projection.text).length === endByte - startByte;
}
function supportWithinProjection(support, projection) {
  return Number.isInteger(support.startByte) && Number.isInteger(support.endByte) && support.startByte >= projection.startByte && support.startByte <= support.endByte && support.endByte <= projection.endByte;
}
var WorkspaceTextProjectionError = class extends Error {
  constructor() {
    super("Workspace text cache projection does not match its rendered lines.");
    this.name = "WorkspaceTextProjectionError";
  }
};
function readingStartLine(reading) {
  return reading.startLine ?? reading.lines[0]?.lineNumber ?? FIRST_READING_LINE;
}

// src/app/workspace/workspace-text-authority.ts
var AUTHORITY_NONE = "none";
var AUTHORITY_PENDING_OPEN = "pending-open";
var AUTHORITY_OPENED = "opened";
var AUTHORITY_OBSTRUCTED = "obstructed";
var HOST_BASIS_FILE = "file";
var HOST_BASIS_MISSING2 = "missing";
var WorkspaceTextAuthorityKinds = Object.freeze({
  None: AUTHORITY_NONE,
  PendingOpen: AUTHORITY_PENDING_OPEN,
  Opened: AUTHORITY_OPENED,
  Obstructed: AUTHORITY_OBSTRUCTED
});
var WorkspaceTextHostBasisKinds = Object.freeze({
  File: HOST_BASIS_FILE,
  Missing: HOST_BASIS_MISSING2
});
function createWorkspaceTextAuthority(profile) {
  return {
    kind: AUTHORITY_NONE,
    profile
  };
}
function pendingWorkspaceTextOpen(profile, filePath, requestId, atMs) {
  return {
    kind: AUTHORITY_PENDING_OPEN,
    profile,
    requestId,
    filePath,
    atMs
  };
}
function openedWorkspaceTextAuthority(options) {
  const materialization = options.materialization ?? materializationFromOptions(options);
  const hostBasis = options.hostBasis ?? WorkspaceTextHostBasisKinds.File;
  const durability = options.durability ?? openedWorkspaceBufferDurability({
    basisHeadId: options.cache?.textBasis?.basisHeadId,
    hostAbsenceBasisHeadId: options.hostAbsenceBasisHeadId,
    hostBasis,
    materialization,
    hostFingerprint: options.hostFingerprint,
    importHeadId: options.importHeadId
  });
  return {
    kind: AUTHORITY_OPENED,
    profile: options.profile,
    filePath: options.filePath,
    bufferId: options.bufferId,
    readOnly: options.readOnly,
    dirty: workspaceBufferFileDirty(durability) ?? options.dirty,
    durability,
    materialization,
    hostBasis,
    hostFingerprint: options.hostFingerprint,
    cache: options.cache,
    pendingClientSeq: options.pendingClientSeq,
    pendingCommandKind: options.pendingCommandKind,
    pendingCommandEvent: options.pendingCommandEvent,
    pendingReceiptId: options.pendingReceiptId,
    pendingIntentStatus: options.pendingIntentStatus,
    blockedByClientSeq: options.blockedByClientSeq,
    lastObstruction: options.lastObstruction,
    lastCommandEvent: options.lastCommandEvent,
    lastReceiptId: options.lastReceiptId,
    lastCausalTransition: options.lastCausalTransition,
    lastCheckpointId: options.lastCheckpointId,
    lastExportReadingId: options.lastExportReadingId
  };
}
function obstructedWorkspaceTextAuthority(profile, filePath, requestId, issue) {
  return {
    kind: AUTHORITY_OBSTRUCTED,
    profile,
    filePath,
    requestId,
    issue
  };
}
function workspaceTextAuthorityWithCache(authority, cache) {
  return {
    ...authority,
    cache
  };
}
function projectedSourceWindow(authority) {
  const cache = authority.cache;
  if (cache?.projection == null || !projectionMatchesAuthority(authority, cache)) {
    return void 0;
  }
  return {
    startLine: cache.startLine,
    lineCount: cache.returnedLineCount,
    totalLineCount: cache.totalLineCount,
    hasMoreBefore: cache.hasMoreBefore,
    hasMoreAfter: cache.hasMoreAfter,
    lines: cache.lines.map((text, index) => ({ lineNumber: cache.startLine + index, text }))
  };
}
function hasVisibleOptimisticText(authority) {
  const status = authority.pendingIntentStatus;
  return status != null && (status !== WorkspaceTextIntentStatuses.Admitted || projectedSourceWindow(authority) == null);
}
function projectionMatchesAuthority(authority, cache) {
  const latestHeadId = authority.lastCausalTransition?.nextHeadId;
  return cache.bufferId === authority.bufferId && cache.projection != null && cache.materialization != null && cache.materialization.key.basis.headId === cache.projection.basisHeadId && workspaceTextProjectionMatchesLines(cache.projection, cache.lines) && (latestHeadId == null || cache.projection.basisHeadId === latestHeadId);
}
function workspaceTextAuthorityWithReceipt(authority, receiptId, evidence = {}) {
  const causalTransition = evidence.causalTransition;
  const durability = workspaceBufferDurabilityWithAdmittedTransition(
    authority.durability,
    causalTransition == null ? void 0 : {
      receiptId,
      admittedTickId: causalTransition.admittedTickId,
      nextHeadId: causalTransition.nextHeadId
    },
    evidence.lineChanges,
    evidence.lineChanges?.basisHeadId
  );
  return {
    ...authority,
    dirty: workspaceBufferFileDirty(durability) ?? authority.dirty,
    durability,
    materialization: WorkspaceMaterializationKinds.Unmaterialized,
    pendingCommandEvent: void 0,
    pendingReceiptId: receiptId,
    pendingIntentStatus: WorkspaceTextIntentStatuses.Admitted,
    lastReceiptId: receiptId,
    ...causalTransition == null ? {} : { lastCausalTransition: causalTransition }
  };
}
function workspaceTextAuthorityWithPendingEdit(authority, pendingClientSeq, pendingCommandKind, pendingCommandEvent) {
  const durability = workspaceBufferDurabilityWithPendingIntent(
    authority.durability,
    pendingClientSeq,
    WorkspaceTextIntentStatuses.Predicted,
    pendingCommandKind
  );
  return {
    ...authority,
    dirty: workspaceBufferFileDirty(durability) ?? authority.dirty,
    durability,
    materialization: WorkspaceMaterializationKinds.Unmaterialized,
    pendingClientSeq,
    pendingCommandKind,
    pendingCommandEvent,
    pendingIntentStatus: WorkspaceTextIntentStatuses.Predicted,
    lastObstruction: void 0,
    lastCommandEvent: pendingCommandEvent?.event ?? authority.lastCommandEvent
  };
}
function workspaceTextAuthorityWithLastCommandEvent(authority, lastCommandEvent) {
  return {
    ...authority,
    pendingCommandEvent: void 0,
    lastCommandEvent
  };
}
function workspaceTextAuthorityWithObstruction(authority, pendingClientSeq, issue) {
  const durability = workspaceBufferDurabilityWithPendingStatus(
    authority.durability,
    authority.pendingClientSeq ?? pendingClientSeq,
    WorkspaceTextIntentStatuses.Obstructed
  );
  return {
    ...authority,
    dirty: workspaceBufferFileDirty(durability) ?? authority.dirty,
    durability,
    materialization: WorkspaceMaterializationKinds.Unmaterialized,
    pendingClientSeq: authority.pendingClientSeq ?? pendingClientSeq,
    pendingIntentStatus: WorkspaceTextIntentStatuses.Obstructed,
    blockedByClientSeq: pendingClientSeq,
    lastObstruction: issue
  };
}
function workspaceTextAuthorityWithBlockedIntent(authority) {
  const durability = workspaceBufferDurabilityWithPendingStatus(
    authority.durability,
    authority.pendingClientSeq,
    WorkspaceTextIntentStatuses.Blocked
  );
  return {
    ...authority,
    dirty: workspaceBufferFileDirty(durability) ?? authority.dirty,
    durability,
    materialization: WorkspaceMaterializationKinds.Unmaterialized,
    pendingIntentStatus: WorkspaceTextIntentStatuses.Blocked
  };
}
function workspaceTextAuthorityWithCheckpoint(authority, checkpointId, basisHeadId) {
  const durability = workspaceBufferDurabilityWithCheckpoint(
    authority.durability,
    checkpointId,
    basisHeadId
  );
  return {
    ...authority,
    dirty: workspaceBufferFileDirty(durability) ?? authority.dirty,
    durability,
    pendingClientSeq: void 0,
    pendingCommandKind: void 0,
    pendingCommandEvent: void 0,
    pendingReceiptId: void 0,
    pendingIntentStatus: void 0,
    blockedByClientSeq: void 0,
    lastObstruction: void 0,
    lastCheckpointId: checkpointId
  };
}
function workspaceTextAuthorityWithExport(authority, readingId, basisHeadId, hostFingerprint) {
  const durability = workspaceBufferDurabilityWithExport(
    authority.durability,
    readingId,
    basisHeadId,
    hostFingerprint
  );
  return {
    ...authority,
    dirty: workspaceBufferFileDirty(durability) ?? authority.dirty,
    durability,
    hostBasis: WorkspaceTextHostBasisKinds.File,
    hostFingerprint,
    materialization: WorkspaceMaterializationKinds.Materialized,
    pendingClientSeq: void 0,
    pendingCommandKind: void 0,
    pendingCommandEvent: void 0,
    pendingReceiptId: void 0,
    pendingIntentStatus: void 0,
    blockedByClientSeq: void 0,
    lastObstruction: void 0,
    lastExportReadingId: readingId
  };
}
function isWorkspaceTextAuthorityOpened(authority) {
  return authority.kind === AUTHORITY_OPENED;
}
function materializationFromOptions(options) {
  return options.dirty ? WorkspaceMaterializationKinds.Unmaterialized : WorkspaceMaterializationKinds.Materialized;
}
function editorFromFullWorkspaceTextCache(authority, existing) {
  return editorFromFullWorkspaceTextReadingCache({
    filePath: authority.filePath,
    dirty: authority.dirty,
    readOnly: authority.readOnly,
    cache: authority.cache,
    existing
  });
}
function workspaceTextAuthorityPosture(authority) {
  if (authority.kind === AUTHORITY_OPENED) {
    return workspaceTextReadingCachePosture({
      kind: authority.kind,
      dirty: authority.dirty,
      cache: authority.cache,
      lastCheckpointId: authority.lastCheckpointId,
      lastExportReadingId: authority.lastExportReadingId
    });
  }
  return workspaceTextReadingCachePosture({
    kind: authority.kind === AUTHORITY_NONE ? WorkspaceTextReadingPostures.NoText : authority.kind
  });
}

// src/app/workspace/workspace-buffer-registry.ts
function emptyWorkspaceBufferRegistry() {
  return {};
}
function findWorkspaceBufferRecordByPath(model, pathBinding) {
  return Object.values(workspaceBuffers(model)).find((record) => record.pathBinding === pathBinding);
}
function clearActiveWorkspaceBuffer(model) {
  return {
    ...model,
    activeBufferId: void 0,
    editor: void 0,
    sourceHighlight: void 0,
    sourceHighlightLoading: false,
    graftInfo: void 0,
    graftLoading: false,
    graftSelectedIndex: 0,
    expandedProjectionLaneIndex: void 0
  };
}
function activateWorkspaceBufferRecord(model, record, atMs) {
  const activated = {
    ...record,
    lastActivatedAt: atMs
  };
  return {
    ...model,
    activeBufferId: record.bufferId,
    buffers: {
      ...workspaceBuffers(model),
      [record.bufferId]: activated
    },
    editor: record.editorProjection,
    textAuthority: record.textAuthority,
    viewMode: ViewModes.Source,
    focusPane: FocusPanes.Editor,
    fileSearchEditing: false,
    sourceHighlight: record.sourceHighlight,
    sourceHighlightLoading: false,
    graftInfo: record.graftInfo,
    graftLoading: false,
    graftSelectedIndex: record.graftSelectedIndex,
    expandedProjectionLaneIndex: void 0
  };
}
function syncActiveWorkspaceBufferRecord(model) {
  const record = activeWorkspaceBufferRecord(model);
  if (record == null) {
    return model;
  }
  const buffers = workspaceBuffers(model);
  const existing = buffers[record.bufferId];
  if (model.activeBufferId === record.bufferId && sameWorkspaceBufferRecord(existing, record)) {
    return model;
  }
  return {
    ...model,
    activeBufferId: record.bufferId,
    buffers: {
      ...buffers,
      [record.bufferId]: record
    }
  };
}
function activeWorkspaceBufferRecord(model) {
  const authority = model.textAuthority;
  const editor = model.editor;
  if (authority?.kind !== WorkspaceTextAuthorityKinds.Opened || editor == null) {
    return void 0;
  }
  const existing = workspaceBuffers(model)[authority.bufferId];
  return {
    bufferId: authority.bufferId,
    pathBinding: authority.filePath,
    textAuthority: authority,
    editorProjection: editor,
    materializationState: authority.materialization,
    sourceHighlight: sourceHighlightForEditor(model, editor),
    graftInfo: graftInfoForEditor(model, editor),
    graftSelectedIndex: model.graftSelectedIndex,
    lastActivatedAt: existing?.lastActivatedAt ?? model.time
  };
}
function workspaceBuffers(model) {
  return model.buffers ?? emptyWorkspaceBufferRegistry();
}
function sourceHighlightForEditor(model, editor) {
  return model.sourceHighlight?.path === editor.path ? model.sourceHighlight : void 0;
}
function graftInfoForEditor(model, editor) {
  return model.graftInfo?.path === editor.path ? model.graftInfo : void 0;
}
function sameWorkspaceBufferRecord(existing, next) {
  if (existing == null) {
    return false;
  }
  return [
    existing.pathBinding === next.pathBinding,
    existing.textAuthority === next.textAuthority,
    existing.editorProjection === next.editorProjection,
    existing.materializationState === next.materializationState,
    existing.sourceHighlight === next.sourceHighlight,
    existing.graftInfo === next.graftInfo,
    existing.graftSelectedIndex === next.graftSelectedIndex,
    existing.lastActivatedAt === next.lastActivatedAt
  ].every(Boolean);
}

// src/app/workspace/msg.ts
var WORKSPACE_MESSAGE_DRAWER_PROGRESS = "drawer-progress";
var WORKSPACE_MESSAGE_GRAFT_DIAGNOSTICS = "graft-diagnostics";
var WORKSPACE_MESSAGE_GRAFT_INFO = "graft-info";
var WORKSPACE_MESSAGE_TOGGLE_PROFILER = "toggle-profiler";
var WORKSPACE_MESSAGE_NOTIFICATION_TICK = "notification-tick";
var WORKSPACE_MESSAGE_TIME_TICK = "time-tick";
var WORKSPACE_MESSAGE_TOGGLE_PERF = "toggle-perf";
var WORKSPACE_MESSAGE_STARTUP_FILE_DRAWER_PROGRESS = "startup-file-drawer-progress";
var WORKSPACE_MESSAGE_RUNTIME_ISSUE = "runtime-issue";
var WORKSPACE_MESSAGE_TEXT_OPEN_RESULT = "text-open-result";
var WORKSPACE_MESSAGE_TEXT_EDIT_RESULT = "text-edit-result";
var WORKSPACE_MESSAGE_TEXT_CHECKPOINT_RESULT = "text-checkpoint-result";
var WORKSPACE_MESSAGE_TEXT_EXPORT_RESULT = "text-export-result";
var WORKSPACE_MESSAGE_TEXT_READ_RESULT = "text-read-result";
var WORKSPACE_MESSAGE_CAUSAL_LINE_CHANGES_RESULT = "causal-line-changes-result";
var WORKSPACE_MESSAGE_WHY_RANGE_RESULT = "why-range-result";
var WORKSPACE_MESSAGE_COMMAND_LINE_FILE_PREVIEW_RESULT = "command-line-file-preview-result";
var WORKSPACE_WHY_RANGE_OUTCOME_RANGE = "range";
var WORKSPACE_WHY_RANGE_OUTCOME_OBSTRUCTED = "obstructed";
var WORKSPACE_WHY_RANGE_OUTCOME_FALLBACK = "fallback";
var WORKSPACE_INPUT_MESSAGE_RESIZE = "resize";
var WORKSPACE_INPUT_MESSAGE_KEY = "key";
var WORKSPACE_INPUT_MESSAGE_MOUSE = "mouse";
var WorkspaceMessageTypes = Object.freeze({
  FileExplorerPreviewResult: "file-explorer-preview-result",
  DrawerProgress: WORKSPACE_MESSAGE_DRAWER_PROGRESS,
  GraftDiagnostics: WORKSPACE_MESSAGE_GRAFT_DIAGNOSTICS,
  GraftInfo: WORKSPACE_MESSAGE_GRAFT_INFO,
  ToggleProfiler: WORKSPACE_MESSAGE_TOGGLE_PROFILER,
  NotificationTick: WORKSPACE_MESSAGE_NOTIFICATION_TICK,
  TimeTick: WORKSPACE_MESSAGE_TIME_TICK,
  TogglePerf: WORKSPACE_MESSAGE_TOGGLE_PERF,
  StartupFileDrawerProgress: WORKSPACE_MESSAGE_STARTUP_FILE_DRAWER_PROGRESS,
  RuntimeIssue: WORKSPACE_MESSAGE_RUNTIME_ISSUE,
  TextOpenResult: WORKSPACE_MESSAGE_TEXT_OPEN_RESULT,
  TextEditResult: WORKSPACE_MESSAGE_TEXT_EDIT_RESULT,
  TextCheckpointResult: WORKSPACE_MESSAGE_TEXT_CHECKPOINT_RESULT,
  TextExportResult: WORKSPACE_MESSAGE_TEXT_EXPORT_RESULT,
  TextReadResult: WORKSPACE_MESSAGE_TEXT_READ_RESULT,
  CausalLineChangesResult: WORKSPACE_MESSAGE_CAUSAL_LINE_CHANGES_RESULT,
  WhyRangeResult: WORKSPACE_MESSAGE_WHY_RANGE_RESULT,
  CommandLineFilePreviewResult: WORKSPACE_MESSAGE_COMMAND_LINE_FILE_PREVIEW_RESULT
});
var WorkspaceInputMessageTypes = Object.freeze({
  Resize: WORKSPACE_INPUT_MESSAGE_RESIZE,
  Key: WORKSPACE_INPUT_MESSAGE_KEY,
  Mouse: WORKSPACE_INPUT_MESSAGE_MOUSE
});
var WorkspaceWhyRangeOutcomeKinds = Object.freeze({
  Range: WORKSPACE_WHY_RANGE_OUTCOME_RANGE,
  Obstructed: WORKSPACE_WHY_RANGE_OUTCOME_OBSTRUCTED,
  Fallback: WORKSPACE_WHY_RANGE_OUTCOME_FALLBACK
});
function workspaceSourceHighlightMessage(msg) {
  return msg;
}
function workspaceCommandLineFilePreviewMessage(msg) {
  return {
    type: WorkspaceMessageTypes.CommandLineFilePreviewResult,
    ...msg
  };
}

// src/app/workspace/file-explorer-preview.ts
var FIRST_LINE3 = 0;
function synchronizeFileExplorerPreview(result, source, highlighter) {
  const [model, commands] = result;
  const entry = fileExplorerHasFocus(model) ? selectedFileSearchEntry(model) : void 0;
  if (entry?.kind !== FileEntryKinds.File) return clearFileExplorerPreview(result);
  if (model.fileExplorerPreview?.entry === entry) return result;
  const requestId = (model.fileExplorerPreviewRequestId ?? 0) + 1;
  const preview = { requestId, entry, result: bufferPreview(model, entry.path) };
  if (preview.result == null && source == null) return result;
  const next = { ...model, fileExplorerPreviewRequestId: requestId, fileExplorerPreview: preview };
  return [next, [...commands, ...previewLoadCommands(preview, source, highlighter)]];
}
function applyFileExplorerPreview(model, msg) {
  return model.fileExplorerPreview?.requestId === msg.requestId && model.fileExplorerPreview.entry === msg.entry && fileExplorerHasFocus(model) ? { ...model, fileExplorerPreview: msg } : model;
}
function clearFileExplorerPreview(result) {
  return result[0].fileExplorerPreview == null ? result : [{ ...result[0], fileExplorerPreview: void 0 }, result[1]];
}
function bufferPreview(model, path) {
  const buffer = openedBuffer(model, path);
  if (buffer != null) return pendingProjectionPreview(buffer) ?? readingPreview(buffer.authority.cache) ?? unsavedBufferPreview(buffer);
  return model.editor?.path === path ? linesPreview(model.editor.lines, model.editor.lines.length) : void 0;
}
function openedBuffer(model, path) {
  if (isWorkspaceTextAuthorityOpened(model.textAuthority) && model.textAuthority.filePath === path) {
    return { authority: model.textAuthority, projection: model.editor?.path === path ? model.editor : void 0 };
  }
  const record = findWorkspaceBufferRecordByPath(model, path);
  return record == null ? void 0 : { authority: record.textAuthority, projection: record.editorProjection };
}
function pendingProjectionPreview(buffer) {
  const pendingEdit = buffer.authority.pendingClientSeq != null;
  const unadmittedEdit = buffer.projection?.dirty === true && !buffer.authority.dirty;
  return pendingEdit || unadmittedEdit ? { kind: FilePreviewKinds.UnsavedBuffer } : void 0;
}
function unsavedBufferPreview(buffer) {
  return buffer.authority.dirty || buffer.projection?.dirty === true ? { kind: FilePreviewKinds.UnsavedBuffer } : void 0;
}
function readingPreview(cache) {
  if (cache == null || cache.startLine !== FIRST_LINE3) return void 0;
  const preview = linesPreview(cache.lines, cache.totalLineCount);
  return cache.truncated ? { ...preview, truncated: true } : preview;
}
function linesPreview(lines, totalLineCount) {
  const shown = lines.slice(0, FILE_PREVIEW_MAX_LINES);
  return { kind: FilePreviewKinds.Loaded, lines: shown, truncated: totalLineCount > shown.length };
}
function loadPreviewCmd(preview, source, highlighter) {
  return async () => {
    let result;
    try {
      result = preview.result ?? source?.loadFilePreview(preview.entry.path) ?? { kind: FilePreviewKinds.Unavailable };
    } catch {
      result = { kind: FilePreviewKinds.Unavailable };
    }
    return {
      type: WorkspaceMessageTypes.FileExplorerPreviewResult,
      ...preview,
      result,
      highlight: await highlightFilePreview(preview.entry.path, result, highlighter)
    };
  };
}
function previewLoadCommands(preview, source, highlighter) {
  return preview.result != null && highlighter == null ? [] : [loadPreviewCmd(preview, source, highlighter)];
}

// src/ports/filepath-style.ts
var FILEPATH_STYLE = Object.freeze({ GitRoot: "git-root", Absolute: "absolute" });
function nextFilepathStyle(style) {
  return style === FILEPATH_STYLE.Absolute ? FILEPATH_STYLE.GitRoot : FILEPATH_STYLE.Absolute;
}

// src/ports/footer-preferences.ts
var FOOTER_LAYOUT = Object.freeze({
  Focused: "focused",
  PerPane: "per-pane",
  Compact: "compact"
});
var LAYOUTS = Object.values(FOOTER_LAYOUT);
function nextFooterLayout(layout, delta) {
  const index = Math.max(0, LAYOUTS.indexOf(layout ?? FOOTER_LAYOUT.Focused));
  return LAYOUTS[((index + delta) % LAYOUTS.length + LAYOUTS.length) % LAYOUTS.length] ?? FOOTER_LAYOUT.Focused;
}

// node_modules/@flyingrobots/bijou-tui/dist/types.js
var QUIT = /* @__PURE__ */ Symbol("QUIT");

// node_modules/@flyingrobots/bijou/dist/core/numeric.js
function normalizeFiniteInt(value) {
  if (value == null || !Number.isFinite(value))
    return void 0;
  return Math.floor(value);
}
function sanitizeInt(value, fallback, min) {
  const safeMin = normalizeFiniteInt(min) ?? 0;
  const safeFallback = Math.max(safeMin, normalizeFiniteInt(fallback) ?? safeMin);
  const safeValue = normalizeFiniteInt(value);
  return safeValue == null ? safeFallback : Math.max(safeMin, safeValue);
}
function sanitizeNonNegativeInt(value, fallback = 0) {
  return sanitizeInt(value, fallback, 0);
}
function sanitizePositiveInt(value, fallback = 1) {
  return sanitizeInt(value, fallback, 1);
}

// node_modules/@flyingrobots/bijou/dist/core/theme/color.part01.js
function isResolvedColor(value) {
  if (typeof value !== "object" || value === null || !("kind" in value) || value.kind !== "resolved-color")
    return false;
  if (!("hex" in value) || typeof value.hex !== "string" || !("rgb" in value))
    return false;
  const rgb2 = value.rgb;
  return Array.isArray(rgb2) && rgb2.length === 3 && typeof rgb2[0] === "number" && typeof rgb2[1] === "number" && typeof rgb2[2] === "number";
}
function tryResolveColor(ref) {
  if (ref == null)
    return void 0;
  if (isResolvedColor(ref))
    return ref;
  const rgb2 = tryHexToRgb(ref);
  if (rgb2 == null)
    return void 0;
  return {
    kind: "resolved-color",
    hex: rgbToHex(rgb2),
    rgb: rgb2
  };
}
function colorHex(ref) {
  if (ref == null)
    return void 0;
  return isResolvedColor(ref) ? ref.hex : ref;
}
function colorRgb(ref) {
  return tryResolveColor(ref)?.rgb;
}
function hexToRgb(hex) {
  let h = hex.startsWith("#") ? hex.slice(1) : hex;
  if (h.length === 3) {
    h = h.split("").map((ch) => ch + ch).join("");
  }
  if (h.length !== 6 || !/^[0-9a-f]{6}$/i.test(h)) {
    throw new Error(`Invalid hex color: "${hex}"`);
  }
  const n = parseInt(h, 16);
  return [n >> 16 & 255, n >> 8 & 255, n & 255];
}
function tryHexToRgb(hex) {
  try {
    return hexToRgb(hex);
  } catch {
    return void 0;
  }
}
function rgbToHex(rgb2) {
  const r = Math.max(0, Math.min(255, Math.round(rgb2[0])));
  const g = Math.max(0, Math.min(255, Math.round(rgb2[1])));
  const b = Math.max(0, Math.min(255, Math.round(rgb2[2])));
  return "#" + (1 << 24 | r << 16 | g << 8 | b).toString(16).slice(1);
}

// node_modules/@flyingrobots/bijou/dist/core/render/packed-cell.part01.js
var CELL_STRIDE = 10;
var OFF_CHAR = 0;
var OFF_FG_R = 2;
var OFF_FG_G = 3;
var OFF_FG_B = 4;
var OFF_BG_R = 5;
var OFF_BG_G = 6;
var OFF_BG_B = 7;
var OFF_FLAGS = 8;
var OFF_ALPHA = 9;
var FLAG_BOLD = 1 << 0;
var FLAG_DIM = 1 << 1;
var FLAG_STRIKETHROUGH = 1 << 2;
var FLAG_INVERSE = 1 << 3;
var UNDERLINE_SHIFT = 4;
var UNDERLINE_MASK = 3 << UNDERLINE_SHIFT;
var UNDERLINE_NONE = 0 << UNDERLINE_SHIFT;
var UNDERLINE_SOLID = 1 << UNDERLINE_SHIFT;
var UNDERLINE_CURLY = 2 << UNDERLINE_SHIFT;
var UNDERLINE_DOTDASH = 3 << UNDERLINE_SHIFT;
var FLAG_DASHED = 1 << 6;
var FLAG_EMPTY = 1 << 7;
var OPACITY_MASK = 63;
var FLAG_FG_SET = 1 << 6;
var FLAG_BG_SET = 1 << 7;
var SIDE_TABLE_THRESHOLD = 61440;
var MODIFIER_TO_FLAG = {
  "bold": FLAG_BOLD,
  "dim": FLAG_DIM,
  "strikethrough": FLAG_STRIKETHROUGH,
  "inverse": FLAG_INVERSE
};
var MODIFIER_UNDERLINE_MAP = {
  "underline": UNDERLINE_SOLID,
  "curly-underline": UNDERLINE_CURLY,
  "dotted-underline": UNDERLINE_DOTDASH,
  "dashed-underline": UNDERLINE_DOTDASH | FLAG_DASHED
};
function encodeModifiers(modifiers) {
  if (!modifiers || modifiers.length === 0)
    return 0;
  let flags = 0;
  for (const mod of modifiers) {
    const flag = MODIFIER_TO_FLAG[mod];
    if (flag !== void 0) {
      flags |= flag;
    } else {
      const underline = MODIFIER_UNDERLINE_MAP[mod];
      if (underline !== void 0) {
        flags = flags & ~(UNDERLINE_MASK | FLAG_DASHED) | underline;
      }
    }
  }
  return flags;
}
function decodeModifiers(flags) {
  const mods = [];
  if (flags & FLAG_BOLD)
    mods.push("bold");
  if (flags & FLAG_DIM)
    mods.push("dim");
  if (flags & FLAG_STRIKETHROUGH)
    mods.push("strikethrough");
  if (flags & FLAG_INVERSE)
    mods.push("inverse");
  const underlineStyle = flags & UNDERLINE_MASK;
  if (underlineStyle === UNDERLINE_SOLID) {
    mods.push("underline");
  } else if (underlineStyle === UNDERLINE_CURLY) {
    mods.push("curly-underline");
  } else if (underlineStyle === UNDERLINE_DOTDASH) {
    mods.push(flags & FLAG_DASHED ? "dashed-underline" : "dotted-underline");
  }
  return mods.length > 0 ? mods : void 0;
}
function hexVal(c) {
  if (c >= 48 && c <= 57)
    return c - 48;
  if (c >= 97 && c <= 102)
    return c - 87;
  if (c >= 65 && c <= 70)
    return c - 55;
  return -1;
}
function hexPair(c1, c2) {
  const hi2 = hexVal(c1);
  const lo = hexVal(c2);
  if (hi2 < 0 || lo < 0)
    return -1;
  return hi2 << 4 | lo;
}
var RGB_OUT = [0, 0, 0];

// node_modules/@flyingrobots/bijou/dist/core/render/packed-cell.part02.js
function parseHex(hex) {
  if (hex.length !== 7 || hex.charCodeAt(0) !== 35)
    return void 0;
  const r = hexPair(hex.charCodeAt(1), hex.charCodeAt(2));
  const g = hexPair(hex.charCodeAt(3), hex.charCodeAt(4));
  const b = hexPair(hex.charCodeAt(5), hex.charCodeAt(6));
  if (r < 0 || g < 0 || b < 0)
    return void 0;
  RGB_OUT[0] = r;
  RGB_OUT[1] = g;
  RGB_OUT[2] = b;
  return RGB_OUT;
}
var HEX_BYTE = Array.from({ length: 256 }, (_value, i) => (i < 16 ? "0" : "") + i.toString(16));
function toHex(r, g, b) {
  return "#" + (HEX_BYTE[r] ?? "00") + (HEX_BYTE[g] ?? "00") + (HEX_BYTE[b] ?? "00");
}
function encodeOpacity(opacity) {
  if (opacity === void 0 || opacity >= 1)
    return 63;
  if (opacity <= 0)
    return 0;
  return Math.round(opacity * 63);
}
function decodeOpacity(quantized) {
  if (quantized >= 63)
    return 1;
  if (quantized <= 0)
    return 0;
  return quantized / 63;
}
var CHAR_EMPTY = 0;
function encodeChar(char, sideTable) {
  if (char.length === 0)
    return CHAR_EMPTY;
  if (char.length === 1) {
    const code = char.charCodeAt(0);
    if (code < SIDE_TABLE_THRESHOLD)
      return code;
  }
  let idx = sideTable.indexOf(char);
  if (idx === -1) {
    idx = sideTable.length;
    sideTable.push(char);
  }
  return SIDE_TABLE_THRESHOLD + idx;
}
function decodeChar(code, sideTable) {
  if (code === CHAR_EMPTY)
    return "";
  if (code >= SIDE_TABLE_THRESHOLD) {
    const idx = code - SIDE_TABLE_THRESHOLD;
    return sideTable[idx] ?? " ";
  }
  return String.fromCodePoint(code);
}
function packCell(buf, cellIndex, charCode, fgR, fgG, fgB, fgSet, bgR, bgG, bgB, bgSet, flags, opacity) {
  const off = cellIndex * CELL_STRIDE;
  buf[off + OFF_CHAR] = charCode & 255;
  buf[off + OFF_CHAR + 1] = charCode >> 8 & 255;
  buf[off + OFF_FG_R] = fgR;
  buf[off + OFF_FG_G] = fgG;
  buf[off + OFF_FG_B] = fgB;
  buf[off + OFF_BG_R] = bgR;
  buf[off + OFF_BG_G] = bgG;
  buf[off + OFF_BG_B] = bgB;
  buf[off + OFF_FLAGS] = flags;
  buf[off + OFF_ALPHA] = opacity & OPACITY_MASK | (fgSet ? FLAG_FG_SET : 0) | (bgSet ? FLAG_BG_SET : 0);
}

// node_modules/@flyingrobots/bijou/dist/core/render/safe-read.js
var TEXT_MODIFIERS = /* @__PURE__ */ new Set([
  "bold",
  "dim",
  "strikethrough",
  "inverse",
  "underline",
  "curly-underline",
  "dotted-underline",
  "dashed-underline"
]);
function byteAt(buf, index) {
  return buf[index] ?? 0;
}
function wordAt(buf, index) {
  return buf[index] ?? 0;
}
function rgbAt(buf, index) {
  return [byteAt(buf, index), byteAt(buf, index + 1), byteAt(buf, index + 2)];
}
function hexAt(buf, index) {
  return toHex(...rgbAt(buf, index));
}
function sgrByteHex(parts, index) {
  return parseInt(parts[index] ?? "0", 10).toString(16).padStart(2, "0");
}
function cellAt(cells, index) {
  const cell = cells[index];
  if (cell === void 0)
    throw new Error(`surface cell ${String(index)} is out of bounds`);
  return cell;
}
function cellModifiers(modifiers) {
  if (modifiers === void 0)
    return void 0;
  const normalized = modifiers.filter((modifier) => TEXT_MODIFIERS.has(modifier));
  return normalized.length > 0 ? normalized : void 0;
}
function cellToken(cell) {
  return {
    hex: colorHex(cell.fg) ?? "",
    bg: colorHex(cell.bg),
    modifiers: cellModifiers(cell.modifiers)
  };
}

// node_modules/@flyingrobots/bijou/dist/ports/surface.js
var FULL_MASK = {
  char: true,
  fg: true,
  bg: true,
  modifiers: true,
  alpha: true
};
function maskCell(cell, mask) {
  return {
    char: mask.char ? cell.char : " ",
    fg: mask.fg ? cell.fg : void 0,
    bg: mask.bg ? cell.bg : void 0,
    fgRGB: mask.fg ? cell.fgRGB : void 0,
    bgRGB: mask.bg ? cell.bgRGB : void 0,
    modifiers: mask.modifiers ? cell.modifiers : void 0,
    empty: mask.alpha ? cell.empty ?? false : false,
    opacity: mask.alpha ? cell.opacity ?? 1 : 1
  };
}
function cloneCell(cell) {
  return {
    char: cell.char,
    fg: cell.fg,
    bg: cell.bg,
    fgRGB: cell.fgRGB,
    bgRGB: cell.bgRGB,
    modifiers: cell.modifiers,
    empty: cell.empty,
    opacity: cell.opacity
  };
}
function copyCellInto(target, source) {
  target.char = source.char;
  target.fg = source.fg;
  target.bg = source.bg;
  target.fgRGB = source.fgRGB;
  target.bgRGB = source.bgRGB;
  target.modifiers = source.modifiers;
  target.empty = source.empty;
  target.opacity = source.opacity;
}
function isPackedSurface(s) {
  return "buffer" in s && s.buffer instanceof Uint8Array;
}
function hexD(c) {
  if (c >= 97)
    return c - 87;
  if (c >= 65)
    return c - 55;
  return c - 48;
}
function inlineHexRGB(hex, out, off) {
  if (hex.length !== 7)
    return false;
  const c1 = hex.charCodeAt(1), c2 = hex.charCodeAt(2);
  const c3 = hex.charCodeAt(3), c4 = hex.charCodeAt(4);
  const c5 = hex.charCodeAt(5), c6 = hex.charCodeAt(6);
  out[off] = hexD(c1) << 4 | hexD(c2);
  out[off + 1] = hexD(c3) << 4 | hexD(c4);
  out[off + 2] = hexD(c5) << 4 | hexD(c6);
  return true;
}
function writeColorRefInto(ref, rgb2, out, off) {
  if (rgb2 !== void 0) {
    out[off] = rgb2[0];
    out[off + 1] = rgb2[1];
    out[off + 2] = rgb2[2];
    return true;
  }
  if (ref == null)
    return false;
  if (isResolvedColor(ref)) {
    out[off] = ref.rgb[0];
    out[off + 1] = ref.rgb[1];
    out[off + 2] = ref.rgb[2];
    return true;
  }
  return inlineHexRGB(ref, out, off);
}
function encodeCellIntoBuf(buf, idx, cell, sideTable) {
  const off = idx * CELL_STRIDE;
  const charCode = encodeChar(cell.char, sideTable);
  buf[off + OFF_CHAR] = charCode & 255;
  buf[off + OFF_CHAR + 1] = charCode >> 8 & 255;
  let alphaBits = 0;
  if (writeColorRefInto(cell.fg, cell.fgRGB, buf, off + OFF_FG_R)) {
    alphaBits |= FLAG_FG_SET;
  } else {
    buf[off + OFF_FG_R] = 0;
    buf[off + OFF_FG_G] = 0;
    buf[off + OFF_FG_B] = 0;
  }
  if (writeColorRefInto(cell.bg, cell.bgRGB, buf, off + OFF_BG_R)) {
    alphaBits |= FLAG_BG_SET;
  } else {
    buf[off + OFF_BG_R] = 0;
    buf[off + OFF_BG_G] = 0;
    buf[off + OFF_BG_B] = 0;
  }
  buf[off + OFF_FLAGS] = encodeModifiers(cell.modifiers) | (cell.empty ? FLAG_EMPTY : 0);
  buf[off + OFF_ALPHA] = encodeOpacity(cell.opacity) & OPACITY_MASK | alphaBits;
}
function decodeCellFromBuf(buf, idx, sideTable) {
  const off = idx * CELL_STRIDE;
  const charCode = byteAt(buf, off + OFF_CHAR) | byteAt(buf, off + OFF_CHAR + 1) << 8;
  const alphaByte = byteAt(buf, off + OFF_ALPHA);
  const flags = byteAt(buf, off + OFF_FLAGS);
  const fgSet = (alphaByte & FLAG_FG_SET) !== 0;
  const bgSet = (alphaByte & FLAG_BG_SET) !== 0;
  const fgRGB = fgSet ? rgbAt(buf, off + OFF_FG_R) : void 0;
  const bgRGB = bgSet ? rgbAt(buf, off + OFF_BG_R) : void 0;
  return {
    char: decodeChar(charCode, sideTable),
    fg: fgSet ? hexAt(buf, off + OFF_FG_R) : void 0,
    bg: bgSet ? hexAt(buf, off + OFF_BG_R) : void 0,
    fgRGB,
    bgRGB,
    modifiers: decodeModifiers(flags & ~FLAG_EMPTY),
    empty: (flags & FLAG_EMPTY) !== 0,
    opacity: decodeOpacity(alphaByte & OPACITY_MASK)
  };
}
function syncCellFromBuf(cell, buf, idx, sideTable, exactOpacity) {
  const decoded = decodeCellFromBuf(buf, idx, sideTable);
  cell.char = decoded.char;
  cell.fg = colorHex(decoded.fg);
  cell.bg = colorHex(decoded.bg);
  cell.fgRGB = colorRgb(decoded.fg);
  cell.bgRGB = colorRgb(decoded.bg);
  cell.modifiers = decoded.modifiers;
  cell.empty = decoded.empty;
  cell.opacity = exactOpacity ?? decoded.opacity;
}
function applyMaskToBuf(buf, idx, source, mask, sideTable) {
  if (source.empty)
    return;
  const off = idx * CELL_STRIDE;
  if (mask.char) {
    const charCode = encodeChar(source.char, sideTable);
    buf[off + OFF_CHAR] = charCode & 255;
    buf[off + OFF_CHAR + 1] = charCode >> 8 & 255;
  }
  if (mask.fg) {
    if (writeColorRefInto(source.fg, source.fgRGB, buf, off + OFF_FG_R)) {
      buf[off + OFF_ALPHA] = byteAt(buf, off + OFF_ALPHA) | FLAG_FG_SET;
    } else {
      buf[off + OFF_FG_R] = 0;
      buf[off + OFF_FG_G] = 0;
      buf[off + OFF_FG_B] = 0;
      buf[off + OFF_ALPHA] = byteAt(buf, off + OFF_ALPHA) & ~FLAG_FG_SET;
    }
  }
  if (mask.bg) {
    if (writeColorRefInto(source.bg, source.bgRGB, buf, off + OFF_BG_R)) {
      buf[off + OFF_ALPHA] = byteAt(buf, off + OFF_ALPHA) | FLAG_BG_SET;
    } else {
      buf[off + OFF_BG_R] = 0;
      buf[off + OFF_BG_G] = 0;
      buf[off + OFF_BG_B] = 0;
      buf[off + OFF_ALPHA] = byteAt(buf, off + OFF_ALPHA) & ~FLAG_BG_SET;
    }
  }
  if (mask.modifiers) {
    const modFlags = encodeModifiers(source.modifiers);
    const existing = byteAt(buf, off + OFF_FLAGS);
    buf[off + OFF_FLAGS] = existing & FLAG_EMPTY | modFlags;
  }
  if (mask.alpha) {
    const existing = byteAt(buf, off + OFF_FLAGS);
    buf[off + OFF_FLAGS] = existing & ~FLAG_EMPTY;
    const alphaByte = byteAt(buf, off + OFF_ALPHA);
    const opacityBits = encodeOpacity(source.opacity ?? 1);
    buf[off + OFF_ALPHA] = alphaByte & ~OPACITY_MASK | opacityBits;
  }
}
function createSurface(width, height, fill) {
  const w = sanitizeNonNegativeInt(width, 0);
  const h = sanitizeNonNegativeInt(height, 0);
  const size = w * h;
  const defaultCell = fill ?? { char: " ", empty: true };
  const sideTable = [];
  const buf = new Uint8Array(size * CELL_STRIDE);
  const dirtyWords = new Uint32Array(Math.ceil(size / 32));
  const renderDirtyWords = new Uint32Array(Math.ceil(size / 32));
  const cells = Array.from({ length: size }, () => cloneCell(defaultCell));
  for (let i = 0; i < size; i++) {
    encodeCellIntoBuf(buf, i, defaultCell, sideTable);
  }
  function markDirty(idx) {
    const wordIndex = idx >> 5, bit = 1 << (idx & 31);
    dirtyWords[wordIndex] = wordAt(dirtyWords, wordIndex) | bit;
    renderDirtyWords[wordIndex] = wordAt(renderDirtyWords, wordIndex) | bit;
  }
  function ensureClean(idx) {
    const wordIndex = idx >> 5;
    const word = wordAt(dirtyWords, wordIndex);
    const bit = 1 << (idx & 31);
    if (word & bit) {
      const cell = cellAt(cells, idx);
      syncCellFromBuf(cell, buf, idx, sideTable, cell.opacity);
      dirtyWords[wordIndex] = word & ~bit;
    }
  }
  function markAllClean() {
    dirtyWords.fill(0);
    renderDirtyWords.fill(0);
  }
  function markAllDirty() {
    dirtyWords.fill(4294967295);
    renderDirtyWords.fill(4294967295);
  }
  function markAllRenderClean() {
    renderDirtyWords.fill(0);
  }
  const surface = {
    width: w,
    height: h,
    cells,
    buffer: buf,
    sideTable,
    renderDirtyWords,
    markAllDirty,
    markAllRenderClean,
    clear() {
      if (size > 0) {
        encodeCellIntoBuf(buf, 0, defaultCell, sideTable);
        for (let i = 1; i < size; i++) {
          const off = i * CELL_STRIDE;
          buf.set(buf.subarray(0, CELL_STRIDE), off);
        }
      }
      for (let i = 0; i < size; i++)
        copyCellInto(cellAt(cells, i), defaultCell);
      markAllClean();
    },
    get(x, y, mask = FULL_MASK) {
      if (x < 0 || x >= w || y < 0 || y >= h) {
        return { char: " ", empty: true };
      }
      const idx = y * w + x;
      ensureClean(idx);
      return maskCell(cellAt(cells, idx), mask);
    },
    set(x, y, cell, mask = FULL_MASK) {
      if (x < 0 || x >= w || y < 0 || y >= h)
        return;
      if (cell.empty)
        return;
      const idx = y * w + x;
      if (mask === FULL_MASK) {
        encodeCellIntoBuf(buf, idx, cell, sideTable);
      } else {
        applyMaskToBuf(buf, idx, cell, mask, sideTable);
      }
      if (mask.alpha) {
        cellAt(cells, idx).opacity = cell.opacity ?? 1;
      }
      markDirty(idx);
    },
    setRGB(x, y, char, fgR, fgG, fgB, bgR, bgG, bgB, flags = 0) {
      if (x < 0 || x >= w || y < 0 || y >= h)
        return;
      const idx = y * w + x;
      const charCode = typeof char === "string" ? encodeChar(char, sideTable) : char;
      const fgSet = fgR >= 0;
      const bgSet = bgR >= 0;
      packCell(buf, idx, charCode, fgSet ? fgR : 0, fgSet ? fgG : 0, fgSet ? fgB : 0, fgSet, bgSet ? bgR : 0, bgSet ? bgG : 0, bgSet ? bgB : 0, bgSet, flags, 63);
      cellAt(cells, idx).opacity = 1;
      markDirty(idx);
    },
    fill(cell, fx = 0, fy = 0, fw = w, fh = h, mask = FULL_MASK) {
      const xStart = Math.max(0, fx);
      const yStart = Math.max(0, fy);
      const xEnd = Math.min(w, xStart + fw);
      const yEnd = Math.min(h, yStart + fh);
      if (xStart >= xEnd || yStart >= yEnd)
        return;
      if (mask === FULL_MASK && !cell.empty) {
        const template = new Uint8Array(CELL_STRIDE);
        encodeCellIntoBuf(template, 0, cell, sideTable);
        for (let y = yStart; y < yEnd; y++) {
          for (let x = xStart; x < xEnd; x++) {
            const idx = y * w + x;
            const off = idx * CELL_STRIDE;
            buf.set(template, off);
            markDirty(idx);
          }
        }
      } else {
        for (let y = yStart; y < yEnd; y++) {
          for (let x = xStart; x < xEnd; x++) {
            const idx = y * w + x;
            applyMaskToBuf(buf, idx, cell, mask, sideTable);
            markDirty(idx);
          }
        }
      }
    },
    blit(source, dx, dy, sx = 0, sy = 0, sw = source.width, sh = source.height, mask = FULL_MASK) {
      const sX = Math.max(0, sx);
      const sY = Math.max(0, sy);
      const sW = Math.min(sw - (sX - sx), source.width - sX);
      const sH = Math.min(sh - (sY - sy), source.height - sY);
      if (sW <= 0 || sH <= 0)
        return;
      const dX = dx + (sX - sx);
      const dY = dy + (sY - sy);
      const xStart = Math.max(0, dX);
      const yStart = Math.max(0, dY);
      const srcXStart = sX + (xStart - dX);
      const srcYStart = sY + (yStart - dY);
      const blitW = Math.min(w - xStart, sW - (srcXStart - sX));
      const blitH = Math.min(h - yStart, sH - (srcYStart - sY));
      if (blitW <= 0 || blitH <= 0)
        return;
      const srcPacked = isPackedSurface(source);
      if (srcPacked && mask === FULL_MASK) {
        const sBuf = source.buffer;
        const sSide = source.sideTable;
        for (let i = 0; i < blitH; i++) {
          const targetY = yStart + i;
          const sourceY = srcYStart + i;
          const tRowBase = targetY * w;
          const sRowBase = sourceY * source.width;
          for (let j = 0; j < blitW; j++) {
            const sOff = (sRowBase + srcXStart + j) * CELL_STRIDE;
            if (byteAt(sBuf, sOff + OFF_FLAGS) & FLAG_EMPTY)
              continue;
            const tOff = (tRowBase + xStart + j) * CELL_STRIDE;
            buf.set(sBuf.subarray(sOff, sOff + CELL_STRIDE), tOff);
            const charCode = byteAt(sBuf, sOff) | byteAt(sBuf, sOff + 1) << 8;
            if (charCode >= SIDE_TABLE_THRESHOLD) {
              const srcChar = sSide[charCode - SIDE_TABLE_THRESHOLD] ?? " ";
              const tCharCode = encodeChar(srcChar, sideTable);
              buf[tOff + OFF_CHAR] = tCharCode & 255;
              buf[tOff + OFF_CHAR + 1] = tCharCode >> 8 & 255;
            }
            markDirty(tRowBase + xStart + j);
          }
        }
        return;
      }
      for (let i = 0; i < blitH; i++) {
        const targetY = yStart + i;
        const sourceY = srcYStart + i;
        const tRowOffset = targetY * w;
        for (let j = 0; j < blitW; j++) {
          const targetX = xStart + j;
          const sourceX = srcXStart + j;
          const tIdx = tRowOffset + targetX;
          const srcCell = source.get(sourceX, sourceY);
          applyMaskToBuf(buf, tIdx, srcCell, mask, sideTable);
          markDirty(tIdx);
        }
      }
    },
    transform(source, matrix, options = {}) {
      const { charMap = {}, mask = FULL_MASK } = options;
      const [a, b, c, d, tx, ty] = matrix;
      const det = a * d - b * c;
      if (Math.abs(det) < 1e-4)
        return;
      for (let y = 0; y < h; y++) {
        for (let x = 0; x < w; x++) {
          const srcX = Math.round((d * (x - tx) - b * (y - ty)) / det);
          const srcY = Math.round((a * (y - ty) - c * (x - tx)) / det);
          if (srcX >= 0 && srcX < source.width && srcY >= 0 && srcY < source.height) {
            const sourceCell = source.get(srcX, srcY);
            if (sourceCell.empty)
              continue;
            const transformedCell = { ...sourceCell };
            const transformedChar = charMap[transformedCell.char];
            if (transformedChar !== void 0) {
              transformedCell.char = transformedChar;
            }
            const idx = y * w + x;
            applyMaskToBuf(buf, idx, transformedCell, mask, sideTable);
            markDirty(idx);
          }
        }
      }
    },
    getRow(y, rx = 0, rw = w - rx, mask = FULL_MASK) {
      if (y < 0 || y >= h)
        return [];
      const xStart = Math.max(0, rx);
      const count = Math.min(w - xStart, rw);
      if (count <= 0)
        return [];
      const base = y * w + xStart;
      for (let i = 0; i < count; i++)
        ensureClean(base + i);
      return cells.slice(base, base + count).map((c) => maskCell(c, mask));
    },
    setRow(y, rowCells, sx = 0, mask = FULL_MASK) {
      if (y < 0 || y >= h)
        return;
      const xStart = Math.max(0, sx);
      const count = Math.min(w - xStart, rowCells.length);
      for (let i = 0; i < count; i++) {
        const idx = y * w + xStart + i;
        applyMaskToBuf(buf, idx, cellAt(rowCells, i), mask, sideTable);
        markDirty(idx);
      }
    },
    clone() {
      const s = createSurface(w, h);
      s.buffer.set(buf);
      for (const entry of sideTable) {
        if (!s.sideTable.includes(entry)) {
          s.sideTable.push(entry);
        }
      }
      s.markAllDirty();
      return s;
    }
  };
  return surface;
}

// node_modules/@flyingrobots/bijou/dist/core/text/grapheme.js
var _segmenter;
function segmenter() {
  _segmenter ??= new Intl.Segmenter("en", { granularity: "grapheme" });
  return _segmenter;
}
function isWideChar(cp) {
  if (cp >= 65281 && cp <= 65376)
    return true;
  if (cp >= 65504 && cp <= 65510)
    return true;
  if (cp >= 11904 && cp <= 12255)
    return true;
  if (cp >= 12288 && cp <= 13311)
    return true;
  if (cp >= 13312 && cp <= 19903)
    return true;
  if (cp >= 19968 && cp <= 40959)
    return true;
  if (cp >= 44032 && cp <= 55203)
    return true;
  if (cp >= 63744 && cp <= 64255)
    return true;
  if (cp >= 65072 && cp <= 65103)
    return true;
  if (cp >= 131072 && cp <= 262143)
    return true;
  if (cp >= 127744 && cp <= 129535)
    return true;
  if (cp >= 129536 && cp <= 129647)
    return true;
  if (cp >= 129648 && cp <= 129791)
    return true;
  if (cp >= 128512 && cp <= 128591)
    return true;
  if (cp >= 128640 && cp <= 128767)
    return true;
  if (cp >= 127456 && cp <= 127487)
    return true;
  if (cp >= 126976 && cp <= 127023)
    return true;
  return false;
}
function segmentGraphemes(str) {
  const segments = segmenter().segment(str);
  const result = [];
  for (const { segment } of segments) {
    result.push(segment);
  }
  return result;
}
var ANSI_SGR_RE = /\x1b\[[0-9;]*m/;
var ANSI_OSC8_RE = /\x1b]8;;[^\x1b\x07]*(?:\x1b\\|\x07)/g;
var ANSI_CONTROL_SEQUENCE_RE = /\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x1b\x07]*(?:\x1b\\|\x07)|[PX^_][\s\S]*?(?:\x1b\\|\x07)|[@-_])/g;
function stripAnsi(str) {
  return str.replace(ANSI_OSC8_RE, "").replace(new RegExp(ANSI_SGR_RE, "g"), "");
}
function sanitizeTerminalText(str, options = {}) {
  const allowAnsiStyling = options.allowAnsiStyling ?? false;
  const allowHyperlinks = options.allowHyperlinks ?? false;
  const tabWidth = Math.max(1, Math.floor(options.tabWidth ?? 2));
  const placeholders = [];
  let text = str.replace(/\r\n?/g, "\n").replace(/\t/g, " ".repeat(tabWidth));
  if (allowHyperlinks) {
    text = stashTerminalSequences(text, ANSI_OSC8_RE, placeholders);
  }
  if (allowAnsiStyling) {
    text = stashTerminalSequences(text, new RegExp(ANSI_SGR_RE, "g"), placeholders);
  }
  text = stripUnsafeControlChars(text.replace(ANSI_CONTROL_SEQUENCE_RE, ""));
  return restoreTerminalSequences(text, placeholders);
}
function stashTerminalSequences(text, pattern, placeholders) {
  return text.replace(pattern, (match) => {
    const index = placeholders.push(match) - 1;
    return `\uE000${String(index)}\uE001`;
  });
}
function restoreTerminalSequences(text, placeholders) {
  return text.replace(/\uE000(\d+)\uE001/g, (_match, rawIndex) => {
    const index = Number.parseInt(rawIndex, 10);
    return placeholders[index] ?? "";
  });
}
function stripUnsafeControlChars(text) {
  let result = "";
  for (const ch of text) {
    const cp = ch.codePointAt(0);
    if (cp === void 0)
      continue;
    if (cp >= 0 && cp <= 8 || cp >= 11 && cp <= 31 || cp === 127)
      continue;
    result += ch;
  }
  return result;
}
function graphemeClusterWidth(grapheme) {
  let maxWidth = 1;
  let hasEmojiPresentation = false;
  for (const ch of grapheme) {
    const cp = ch.codePointAt(0);
    if (cp === void 0)
      continue;
    if (cp === 65039) {
      hasEmojiPresentation = true;
      continue;
    }
    if (cp === 8205 || cp >= 65024 && cp <= 65038 || cp >= 917760 && cp <= 917999) {
      continue;
    }
    if (isWideChar(cp)) {
      maxWidth = 2;
      break;
    }
  }
  if (hasEmojiPresentation && maxWidth < 2)
    maxWidth = 2;
  return maxWidth;
}
function graphemeWidth(str) {
  const clean = stripAnsi(str);
  if (clean.length === 0)
    return 0;
  let width = 0;
  for (const { segment } of segmenter().segment(clean)) {
    width += graphemeClusterWidth(segment);
  }
  return width;
}

// node_modules/@flyingrobots/bijou/dist/core/text/clip.js
function clipToWidth(str, maxWidth) {
  if (maxWidth <= 0)
    return "";
  const stripped = str.replace(new RegExp(ANSI_SGR_RE, "g"), "");
  const graphemes = segmentGraphemes(stripped);
  let result = "";
  let visible = 0;
  let inEscape = false;
  let escBuf = "";
  let hasStyle = false;
  let gi = 0;
  let i = 0;
  while (i < str.length) {
    const ch = str[i];
    if (ch === void 0)
      break;
    if (ch === "\x1B") {
      inEscape = true;
      escBuf = ch;
      i++;
      continue;
    }
    if (inEscape) {
      escBuf += ch;
      if (ch === "m") {
        inEscape = false;
        result += escBuf;
        escBuf = "";
        hasStyle = true;
      }
      i++;
      continue;
    }
    if (gi >= graphemes.length)
      break;
    const grapheme = graphemes[gi];
    if (grapheme === void 0)
      break;
    const gWidth = graphemeClusterWidth(grapheme);
    if (visible + gWidth > maxWidth) {
      if (hasStyle)
        result += "\x1B[0m";
      break;
    }
    result += grapheme;
    visible += gWidth;
    gi++;
    i += grapheme.length;
  }
  return result;
}

// node_modules/@flyingrobots/bijou/dist/core/ansi.js
var RESET_SGR = "\x1B[0m";
var ESC = "\x1B";
var CLEAR_LINE = `${ESC}[K`;

// node_modules/@flyingrobots/bijou/dist/core/text/wrap.js
function tokenizeAnsiText(str) {
  const regex = new RegExp(`${ANSI_SGR_RE.source}|${ANSI_OSC8_RE.source}`, "g");
  const tokens = [];
  let lastIndex = 0;
  for (const match of str.matchAll(regex)) {
    const index = match.index;
    if (index > lastIndex) {
      const raw = str.slice(lastIndex, index);
      for (const grapheme of segmentGraphemes(raw)) {
        tokens.push({
          kind: "grapheme",
          raw: grapheme,
          width: graphemeClusterWidth(grapheme)
        });
      }
    }
    tokens.push({ kind: "ansi", raw: match[0] });
    lastIndex = index + match[0].length;
  }
  if (lastIndex < str.length) {
    const raw = str.slice(lastIndex);
    for (const grapheme of segmentGraphemes(raw)) {
      tokens.push({
        kind: "grapheme",
        raw: grapheme,
        width: graphemeClusterWidth(grapheme)
      });
    }
  }
  return tokens;
}
function prepareWrappedText(str) {
  const source = str ?? "";
  return {
    source,
    lines: source.split("\n").map((line) => ({
      tokens: tokenizeAnsiText(line)
    }))
  };
}
function isResetEscape(raw) {
  return raw === RESET_SGR;
}
var ESC2 = String.fromCharCode(27);
var BEL = String.fromCharCode(7);
var OSC8_PREFIX = `${ESC2}]8;;`;
var OSC8_CLOSE = `${OSC8_PREFIX}${ESC2}\\`;
var OSC8_CLOSE_BEL = `${OSC8_PREFIX}${BEL}`;
function isOsc8Escape(raw) {
  return raw.startsWith(OSC8_PREFIX);
}
function isOsc8Close(raw) {
  return raw === OSC8_CLOSE || raw === OSC8_CLOSE_BEL;
}
function finalizeWrappedLine(raw, activeStyle, activeOsc8) {
  let result = raw;
  if (activeOsc8.length > 0 && !result.endsWith(OSC8_CLOSE) && !result.endsWith(OSC8_CLOSE_BEL)) {
    result += OSC8_CLOSE;
  }
  if (activeStyle.length > 0 && !result.endsWith(RESET_SGR)) {
    result += RESET_SGR;
  }
  return result;
}
function activeAnsiPrefix(activeStyle, activeOsc8) {
  return [
    ...tokenizeAnsiText(activeOsc8),
    ...tokenizeAnsiText(activeStyle)
  ].filter((part) => part.kind === "ansi");
}
function isWhitespaceToken(token) {
  return token.kind === "grapheme" && /^\s+$/.test(token.raw);
}
function tokensWidth(tokens) {
  let width = 0;
  for (const token of tokens) {
    if (token.kind === "grapheme")
      width += token.width;
  }
  return width;
}
function tokensRaw(tokens) {
  return tokens.map((token) => token.raw).join("");
}
function trimLeadingWhitespaceTokens(tokens) {
  const trimmed = [];
  let dropping = true;
  for (const token of tokens) {
    if (dropping && isWhitespaceToken(token))
      continue;
    if (token.kind === "grapheme")
      dropping = false;
    trimmed.push(token);
  }
  return trimmed;
}
function wrapPreparedLine(line, maxWidth) {
  if (line.tokens.length === 0)
    return [""];
  if (maxWidth <= 0)
    return [""];
  const lines = [];
  let currentTokens = [];
  let currentWidth = 0;
  let activeStyle = "";
  let activeOsc8 = "";
  let lastBreakIndex = -1;
  let activeStyleAtLastBreak = "";
  let activeOsc8AtLastBreak = "";
  for (const token of line.tokens) {
    if (token.kind === "ansi") {
      currentTokens.push(token);
      if (isOsc8Escape(token.raw)) {
        activeOsc8 = isOsc8Close(token.raw) ? "" : token.raw;
        continue;
      }
      activeStyle = isResetEscape(token.raw) ? "" : activeStyle + token.raw;
      continue;
    }
    currentTokens.push(token);
    currentWidth += token.width;
    if (isWhitespaceToken(token)) {
      lastBreakIndex = currentTokens.length - 1;
      activeStyleAtLastBreak = activeStyle;
      activeOsc8AtLastBreak = activeOsc8;
    }
    if (currentWidth <= maxWidth) {
      continue;
    }
    if (lastBreakIndex >= 0) {
      const lineTokens2 = currentTokens.slice(0, lastBreakIndex);
      if (tokensWidth(lineTokens2) > 0) {
        lines.push(finalizeWrappedLine(tokensRaw(lineTokens2), activeStyleAtLastBreak, activeOsc8AtLastBreak));
      }
      const remainder = trimLeadingWhitespaceTokens(currentTokens.slice(lastBreakIndex + 1));
      const prefix2 = activeAnsiPrefix(activeStyleAtLastBreak, activeOsc8AtLastBreak);
      currentTokens = prefix2.length === 0 ? remainder : [...prefix2, ...remainder];
      currentWidth = tokensWidth(currentTokens);
      activeStyle = activeStyleAtLastBreak;
      activeOsc8 = activeOsc8AtLastBreak;
      lastBreakIndex = -1;
      activeStyleAtLastBreak = activeStyle;
      activeOsc8AtLastBreak = activeOsc8;
      continue;
    }
    const lineTokens = currentTokens.slice(0, -1);
    if (tokensWidth(lineTokens) > 0) {
      lines.push(finalizeWrappedLine(tokensRaw(lineTokens), activeStyle, activeOsc8));
    }
    const prefix = activeAnsiPrefix(activeStyle, activeOsc8);
    currentTokens = prefix.length === 0 ? [token] : [...prefix, token];
    currentWidth = token.width;
  }
  if (currentWidth > 0) {
    lines.push(finalizeWrappedLine(tokensRaw(currentTokens), activeStyle, activeOsc8));
  }
  return lines.length > 0 ? lines : [""];
}
function wrapPreparedTextToWidth(prepared, maxWidth) {
  return prepared.lines.flatMap((line) => wrapPreparedLine(line, maxWidth));
}
function wrapToWidth(str, maxWidth) {
  return wrapPreparedTextToWidth(prepareWrappedText(str), maxWidth);
}

// node_modules/@flyingrobots/bijou/dist/core/bg-fill.js
var ANSI_SGR_GLOBAL_RE = new RegExp(ANSI_SGR_RE.source, "g");
function shouldApplyBg(ctx) {
  if (!ctx)
    return false;
  if (ctx.theme.noColor)
    return false;
  if (ctx.mode === "pipe" || ctx.mode === "accessible")
    return false;
  return true;
}

// node_modules/@flyingrobots/bijou/dist/core/render/differ.js
var ANSI_ESCAPE = String.fromCharCode(27);
function hasVisibleStyle(cell) {
  return cell.fg !== void 0 || cell.bg !== void 0 || (cell.modifiers?.length ?? 0) > 0;
}
function stringToSurface(text, width, height) {
  const surface = createSurface(width, height);
  const plainText = sanitizeTerminalText(text);
  const lines = plainText.split("\n");
  for (let y = 0; y < Math.min(height, lines.length); y++) {
    const line = lines[y] ?? "";
    const gs = segmentGraphemes(line);
    let x = 0;
    for (const char of gs) {
      if (x >= width)
        break;
      x += writeSurfaceGrapheme(surface, x, y, char);
    }
  }
  return surface;
}
function parseAnsiToSurface(text, width, height) {
  const surface = createSurface(width, height);
  const safeText = sanitizeTerminalText(text, {
    allowAnsiStyling: true,
    allowHyperlinks: true
  });
  const lines = safeText.replace(ANSI_OSC8_RE, "").split("\n");
  const ANSI_RE2 = new RegExp(ANSI_ESCAPE + "\\[([0-9;]*)m", "g");
  for (let y = 0; y < Math.min(height, lines.length); y++) {
    const line = lines[y] ?? "";
    let x = 0;
    let currentFg;
    let currentBg;
    const currentMods = /* @__PURE__ */ new Set();
    const matches = Array.from(line.matchAll(ANSI_RE2));
    let lastIndex = 0;
    for (const match of matches) {
      const matchIndex = match.index;
      const part = line.slice(lastIndex, matchIndex);
      const gs2 = segmentGraphemes(part);
      for (const char of gs2) {
        if (x >= width)
          break;
        x += writeSurfaceGrapheme(surface, x, y, char, {
          fg: currentFg,
          bg: currentBg,
          modifiers: Array.from(currentMods)
        });
      }
      const codeStr = match[1] ?? "";
      if (codeStr === "0" || codeStr === "") {
        currentFg = void 0;
        currentBg = void 0;
        currentMods.clear();
      } else {
        const parts = codeStr.split(";");
        let i = 0;
        while (i < parts.length) {
          const code = parts[i] ?? "";
          if (code === "0") {
            currentFg = void 0;
            currentBg = void 0;
            currentMods.clear();
          } else if (code === "1")
            currentMods.add("bold");
          else if (code === "2")
            currentMods.add("dim");
          else if (code === "3")
            currentMods.add("italic");
          else if (code === "4")
            currentMods.add("underline");
          else if (code === "7")
            currentMods.add("inverse");
          else if (code === "9")
            currentMods.add("strike");
          else if (code === "22") {
            currentMods.delete("bold");
            currentMods.delete("dim");
          } else if (code === "23")
            currentMods.delete("italic");
          else if (code === "24")
            currentMods.delete("underline");
          else if (code === "27")
            currentMods.delete("inverse");
          else if (code === "29")
            currentMods.delete("strike");
          else if (code === "39")
            currentFg = void 0;
          else if (code === "49")
            currentBg = void 0;
          else if (code === "38" && parts[i + 1] === "2") {
            const r = sgrByteHex(parts, i + 2);
            const g = sgrByteHex(parts, i + 3);
            const b = sgrByteHex(parts, i + 4);
            currentFg = "#" + r + g + b;
            i += 4;
          } else if (code === "48" && parts[i + 1] === "2") {
            const r = sgrByteHex(parts, i + 2);
            const g = sgrByteHex(parts, i + 3);
            const b = sgrByteHex(parts, i + 4);
            currentBg = "#" + r + g + b;
            i += 4;
          }
          i++;
        }
      }
      lastIndex = matchIndex + match[0].length;
    }
    const remaining = line.slice(lastIndex);
    const gs = segmentGraphemes(remaining);
    for (const char of gs) {
      if (x >= width)
        break;
      x += writeSurfaceGrapheme(surface, x, y, char, {
        fg: currentFg,
        bg: currentBg,
        modifiers: Array.from(currentMods)
      });
    }
  }
  return surface;
}
function writeSurfaceGrapheme(surface, x, y, char, style) {
  if (x >= surface.width)
    return 0;
  const width = Math.max(1, graphemeClusterWidth(char));
  if (isPackedSurface(surface) && (style?.fg || style?.bg)) {
    const fg = colorRgb(style.fg);
    let fR = -1, fG = 0, fB = 0;
    if (fg) {
      fR = fg[0];
      fG = fg[1];
      fB = fg[2];
    }
    const bg = colorRgb(style.bg);
    let bR = -1, bG = 0, bB = 0;
    if (bg) {
      bR = bg[0];
      bG = bg[1];
      bB = bg[2];
    }
    surface.setRGB(x, y, char, fR, fG, fB, bR, bG, bB);
    for (let offset = 1; offset < width && x + offset < surface.width; offset++) {
      surface.setRGB(x + offset, y, "", fR, fG, fB, bR, bG, bB);
    }
  } else {
    surface.set(x, y, { char, ...style, empty: false });
    for (let offset = 1; offset < width && x + offset < surface.width; offset++) {
      surface.set(x + offset, y, { char: "", ...style, empty: false });
    }
  }
  return width;
}
function surfaceToString(surface, style) {
  const lines = [];
  for (let y = 0; y < surface.height; y++) {
    let line = "";
    for (let x = 0; x < surface.width; x++) {
      const cell = surface.get(x, y);
      line += hasVisibleStyle(cell) ? style.styled(cellToken(cell), cell.char) : cell.char;
    }
    lines.push(line);
  }
  return lines.join("\n");
}
var EMPTY_PACKED = new Uint8Array(CELL_STRIDE);
EMPTY_PACKED[0] = 32;
EMPTY_PACKED[8] = FLAG_EMPTY;
EMPTY_PACKED[9] = 63;
var textEncoder = new TextEncoder();
var textDecoder = new TextDecoder("utf-8");

// node_modules/@flyingrobots/bijou-tui/dist/commands.js
function quit() {
  return () => QUIT;
}

// node_modules/@flyingrobots/bijou-tui/dist/viewport.part01.js
var ANSI_RE = new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*m`, "g");
function stripAnsi2(str) {
  return str.replace(ANSI_RE, "");
}
function visibleLength(str) {
  return graphemeWidth(str);
}
var clipToWidth2 = clipToWidth;

// node_modules/@flyingrobots/bijou-tui/dist/viewport.part02.js
function sliceAnsi(str, startCol, endCol) {
  const stripped = stripAnsi2(str);
  const graphemes = segmentGraphemes(stripped);
  let visible = 0;
  let inEscape = false;
  let escBuf = "";
  let activeAnsi = "";
  let result = "";
  let collecting = false;
  let hasStyle = false;
  let didBreakAtEnd = false;
  let gi = 0;
  let i = 0;
  while (i < str.length) {
    const ch = str.charAt(i);
    if (ch === "\x1B") {
      inEscape = true;
      escBuf = ch;
      i++;
      continue;
    }
    if (inEscape) {
      escBuf += ch;
      if (ch === "m") {
        inEscape = false;
        if (collecting) {
          result += escBuf;
          hasStyle = true;
        } else {
          activeAnsi += escBuf;
        }
        escBuf = "";
      }
      i++;
      continue;
    }
    if (gi >= graphemes.length)
      break;
    const grapheme = graphemes[gi];
    if (grapheme === void 0)
      break;
    const gWidth = graphemeClusterWidth(grapheme);
    if (visible >= endCol) {
      if (hasStyle)
        result += "\x1B[0m";
      didBreakAtEnd = true;
      break;
    }
    if (visible + gWidth > startCol) {
      if (!collecting) {
        collecting = true;
        result = activeAnsi;
        if (activeAnsi.length > 0)
          hasStyle = true;
      }
      result += grapheme;
    }
    visible += gWidth;
    gi++;
    i += grapheme.length;
  }
  if (collecting && hasStyle && !didBreakAtEnd)
    result += "\x1B[0m";
  return result;
}

// node_modules/@flyingrobots/bijou-tui/dist/viewport.part03.js
function tokenizeAnsi(str, width) {
  const stripped = stripAnsi2(str);
  const graphemes = segmentGraphemes(stripped);
  const result = [];
  let inEscape = false;
  let escBuf = "";
  let activeAnsi = "";
  let gi = 0;
  let i = 0;
  let visibleCount = 0;
  while (i < str.length && visibleCount < width) {
    const ch = str.charAt(i);
    if (ch === "\x1B") {
      inEscape = true;
      escBuf = ch;
      i++;
      continue;
    }
    if (inEscape) {
      escBuf += ch;
      if (ch === "m") {
        inEscape = false;
        activeAnsi += escBuf;
        escBuf = "";
      }
      i++;
      continue;
    }
    if (gi >= graphemes.length)
      break;
    const grapheme = graphemes[gi];
    if (grapheme === void 0)
      break;
    const gWidth = graphemeClusterWidth(grapheme);
    if (visibleCount + gWidth > width)
      break;
    const styledGrapheme = activeAnsi + grapheme + "\x1B[0m";
    result.push(styledGrapheme);
    if (gWidth === 2)
      result.push("");
    visibleCount += gWidth;
    gi++;
    i += grapheme.length;
  }
  while (result.length < width) {
    result.push(" ");
  }
  return result;
}
var SCROLLBAR_TRACK = "\u2502";
var SCROLLBAR_THUMB = "\u2588";
var SCROLLBAR_TRACK_CELL = { char: SCROLLBAR_TRACK, empty: false };
var SCROLLBAR_THUMB_CELL = { char: SCROLLBAR_THUMB, empty: false };
function renderScrollbar(viewportHeight, totalLines, scrollY, trackChar = SCROLLBAR_TRACK, thumbChar = SCROLLBAR_THUMB) {
  if (totalLines <= viewportHeight) {
    return Array.from({ length: viewportHeight }).fill(" ");
  }
  const thumbSize = Math.max(1, Math.round(viewportHeight / totalLines * viewportHeight));
  const maxScroll = totalLines - viewportHeight;
  const scrollFraction = maxScroll > 0 ? scrollY / maxScroll : 0;
  const thumbStart = Math.round(scrollFraction * (viewportHeight - thumbSize));
  const bar = [];
  for (let i = 0; i < viewportHeight; i++) {
    bar.push(i >= thumbStart && i < thumbStart + thumbSize ? thumbChar : trackChar);
  }
  return bar;
}
function resolveViewportContentWidth(width, needsScrollbar, scrollbarMode) {
  if (!needsScrollbar)
    return width;
  return scrollbarMode === "overlay" ? width : Math.max(0, width - 1);
}

// node_modules/@flyingrobots/bijou-tui/dist/viewport.part04.js
function overlayScrollbarChar(line, width, railChar) {
  if (width <= 0)
    return "";
  if (width === 1)
    return railChar;
  const prefixWidth = width - 1;
  const prefix = sliceAnsi(line, 0, prefixWidth);
  const prefixVisible = visibleLength(prefix);
  return prefix + " ".repeat(Math.max(0, prefixWidth - prefixVisible)) + railChar;
}
function viewport(options) {
  const { width, height, content, scrollY = 0, scrollX = 0, showScrollbar = true, scrollbarMode = "gutter", scrollbarTrackChar = SCROLLBAR_TRACK, scrollbarThumbChar = SCROLLBAR_THUMB } = options;
  const allLines = content.split("\n");
  const totalLines = allLines.length;
  const maxScroll = Math.max(0, totalLines - height);
  const clampedY = Math.max(0, Math.min(scrollY, maxScroll));
  const needsScrollbar = showScrollbar && totalLines > height;
  const contentWidth = resolveViewportContentWidth(width, needsScrollbar, scrollbarMode);
  const visibleSlice = allLines.slice(clampedY, clampedY + height);
  while (visibleSlice.length < height) {
    visibleSlice.push("");
  }
  const rendered = visibleSlice.map((line) => {
    let sliced;
    if (scrollX > 0) {
      sliced = sliceAnsi(line, scrollX, scrollX + contentWidth);
    } else {
      const vis = visibleLength(line);
      sliced = vis > contentWidth ? clipToWidth2(line, contentWidth) : line;
    }
    const slicedVis = visibleLength(sliced);
    return slicedVis < contentWidth ? sliced + " ".repeat(contentWidth - slicedVis) : sliced;
  });
  if (needsScrollbar) {
    const bar = renderScrollbar(height, totalLines, clampedY, scrollbarTrackChar, scrollbarThumbChar);
    return rendered.map((line, i) => scrollbarMode === "overlay" ? overlayScrollbarChar(line, width, bar[i] ?? " ") : line + (bar[i] ?? " ")).join("\n");
  }
  return rendered.join("\n");
}

// node_modules/@flyingrobots/bijou-tui/dist/layout-node-surface.js
function layoutNodeToSurface(node) {
  const localization = localizeLayout(node);
  const surface = createSurface(localization.width, localization.height);
  paintLayoutNodeWithOffset(surface, node, localization.dx, localization.dy);
  return surface;
}
function localizeLayout(node) {
  const bounds = measureLayoutBounds(node);
  return {
    width: Math.max(0, bounds.maxX - bounds.minX),
    height: Math.max(0, bounds.maxY - bounds.minY),
    dx: -bounds.minX,
    dy: -bounds.minY
  };
}
function paintLayoutNodeWithOffset(target, node, dx, dy) {
  if (node.surface) {
    target.blit(node.surface, node.rect.x + dx, node.rect.y + dy);
  }
  for (const child of node.children) {
    paintLayoutNodeWithOffset(target, child, dx, dy);
  }
}
function measureLayoutBounds(node) {
  let minX = node.rect.x;
  let minY = node.rect.y;
  let maxX = node.rect.x + node.rect.width;
  let maxY = node.rect.y + node.rect.height;
  for (const child of node.children) {
    const childBounds = measureLayoutBounds(child);
    minX = Math.min(minX, childBounds.minX);
    minY = Math.min(minY, childBounds.minY);
    maxX = Math.max(maxX, childBounds.maxX);
    maxY = Math.max(maxY, childBounds.maxY);
  }
  return { minX, minY, maxX, maxY };
}

// node_modules/@flyingrobots/bijou-tui/dist/viewport.part06.js
function normalizeViewportContent(content) {
  if (isSurfaceContent(content))
    return content;
  return layoutNodeToSurface(content);
}
function isSurfaceContent(value) {
  return "cells" in value;
}

// node_modules/@flyingrobots/bijou-tui/dist/viewport.part05.js
function viewportSurface(options) {
  const { width, height, content, scrollY = 0, scrollX = 0, showScrollbar = true, scrollbarMode = "gutter", scrollbarTrackChar = SCROLLBAR_TRACK, scrollbarThumbChar = SCROLLBAR_THUMB, scrollbarTrackCell = SCROLLBAR_TRACK_CELL, scrollbarThumbCell = SCROLLBAR_THUMB_CELL } = options;
  const safeWidth = Math.max(0, Math.floor(width));
  const safeHeight = Math.max(0, Math.floor(height));
  if (typeof content === "string") {
    return parseAnsiToSurface(viewport({
      width: safeWidth,
      height: safeHeight,
      content,
      scrollY,
      scrollX,
      showScrollbar,
      scrollbarMode,
      scrollbarTrackChar,
      scrollbarThumbChar
    }), safeWidth, safeHeight);
  }
  const normalizedContent = normalizeViewportContent(content);
  const result = createSurface(safeWidth, safeHeight, { char: " ", empty: false });
  const totalLines = normalizedContent.height;
  const maxScroll = Math.max(0, totalLines - safeHeight);
  const clampedY = Math.max(0, Math.min(scrollY, maxScroll));
  const needsScrollbar = showScrollbar && totalLines > safeHeight;
  const contentWidth = resolveViewportContentWidth(safeWidth, needsScrollbar, scrollbarMode);
  if (contentWidth > 0 && safeHeight > 0) {
    result.blit(normalizedContent, 0, 0, Math.max(0, scrollX), clampedY, contentWidth, safeHeight);
  }
  if (needsScrollbar && safeWidth > 0) {
    const bar = renderScrollbar(safeHeight, totalLines, clampedY, scrollbarTrackChar, scrollbarThumbChar);
    const scrollbarX = safeWidth - 1;
    for (let y = 0; y < safeHeight; y++) {
      const rail = bar[y] ?? " ";
      const cell = rail === scrollbarThumbChar ? scrollbarThumbCell : scrollbarTrackCell;
      result.set(scrollbarX, y, { ...cell, char: rail, empty: false });
    }
  }
  return result;
}

// node_modules/@flyingrobots/bijou-tui/dist/overlay.part03.js
function styleFromToken(token, ctx) {
  if (!ctx || token == null)
    return {};
  const style = {
    fg: token.hex,
    bg: token.bg,
    modifiers: token.modifiers ? [...token.modifiers] : void 0
  };
  if (token.fgRGB)
    style.fgRGB = token.fgRGB;
  if (token.bgRGB)
    style.bgRGB = token.bgRGB;
  return style;
}
function backgroundStyleFromToken(token, ctx) {
  if (!ctx || !shouldApplyBg(ctx) || !token?.bg)
    return {};
  const style = { bg: token.bg };
  if (token.bgRGB)
    style.bgRGB = token.bgRGB;
  return style;
}
function mergeStyles(base, extra) {
  const modifiers = [...base.modifiers ?? [], ...extra.modifiers ?? []];
  const fg = extra.fg ?? base.fg;
  const bg = extra.bg ?? base.bg;
  return {
    fg,
    bg,
    // When extra.fg overrides base.fg, use extra's fgRGB (may be
    // undefined — correctly clearing the pre-parsed cache so the
    // differ falls back to inlineHexRGB for the new hex string).
    // When extra.fg is absent, inherit base's fgRGB if available.
    fgRGB: extra.fg != null ? extra.fgRGB : extra.fgRGB ?? base.fgRGB,
    bgRGB: extra.bg != null ? extra.bgRGB : extra.bgRGB ?? base.bgRGB,
    modifiers: modifiers.length > 0 ? Array.from(new Set(modifiers)) : void 0
  };
}
function withFallbackBackground(style, background) {
  if (style.bg != null || style.bgRGB != null)
    return style;
  if (background.bg == null && background.bgRGB == null)
    return style;
  return {
    ...style,
    bg: background.bg,
    bgRGB: background.bgRGB
  };
}
function plainSurfaceToString(surface) {
  const lines = [];
  for (let y = 0; y < surface.height; y++) {
    let line = "";
    for (let x = 0; x < surface.width; x++) {
      line += surface.get(x, y).char;
    }
    lines.push(line);
  }
  return lines.join("\n");
}
function overlayContentFromSurface(surface, ctx) {
  return ctx ? surfaceToString(surface, ctx.style) : plainSurfaceToString(surface);
}
function setStyledCell(surface, x, y, char, style, numStyle) {
  if (numStyle && isPackedSurface(surface)) {
    surface.setRGB(x, y, char, numStyle.fR, numStyle.fG, numStyle.fB, numStyle.bR, numStyle.bG, numStyle.bB, numStyle.fl);
  } else {
    surface.set(x, y, { char, ...style, empty: false });
  }
}
function setStyledGrapheme(surface, x, y, char, style, numStyle) {
  if (x >= surface.width)
    return 0;
  const width = Math.max(1, graphemeClusterWidth(char));
  setStyledCell(surface, x, y, char, style, numStyle);
  for (let offset = 1; offset < width && x + offset < surface.width; offset++) {
    setStyledCell(surface, x + offset, y, "", style);
  }
  return width;
}

// node_modules/@flyingrobots/bijou-tui/dist/overlay.part01.js
function resolvedColorRgb(ref) {
  const rgb2 = isResolvedColorRecord(ref) ? ref["rgb"] : void 0;
  return isRgbTuple(rgb2) ? rgb2 : void 0;
}
function resolvedColorHex(ref) {
  if (typeof ref === "string")
    return ref;
  const hex = isResolvedColorRecord(ref) ? ref["hex"] : void 0;
  return typeof hex === "string" ? hex : void 0;
}
function isResolvedColorRecord(ref) {
  return typeof ref === "object" && ref !== null && "kind" in ref && ref.kind === "resolved-color";
}
function isRgbTuple(value) {
  return Array.isArray(value) && value.length === 3 && value.every((channel) => typeof channel === "number");
}
var BORDER = {
  tl: "\u250C",
  // ┌
  tr: "\u2510",
  // ┐
  bl: "\u2514",
  // └
  br: "\u2518",
  // ┘
  h: "\u2500",
  // ─
  v: "\u2502"
  // │
};

// node_modules/@flyingrobots/bijou-tui/dist/overlay.part04.js
function lineSurface(text, style = {}) {
  if (text.length === 0)
    return createSurface(0, 1);
  const plain = stripAnsi(text);
  const width = Math.max(0, visibleLength(text));
  if (width === 0)
    return createSurface(0, 1);
  if (plain !== text && style.fg == null && style.bg == null && style.modifiers == null) {
    return parseAnsiToSurface(text, width, 1);
  }
  const graphemes = segmentGraphemes(plain);
  const surface = createSurface(width, 1);
  let ns;
  if (isPackedSurface(surface)) {
    let fR = -1, fG = 0, fB = 0, bR = -1, bG = 0, bB = 0;
    const fgHex = resolvedColorHex(style.fg);
    const fgRgb = style.fgRGB ?? resolvedColorRgb(style.fg) ?? (fgHex ? parseHex(fgHex) : void 0);
    if (fgRgb) {
      [fR, fG, fB] = fgRgb;
    }
    const bgHex = resolvedColorHex(style.bg);
    const bgRgb = style.bgRGB ?? resolvedColorRgb(style.bg) ?? (bgHex ? parseHex(bgHex) : void 0);
    if (bgRgb) {
      [bR, bG, bB] = bgRgb;
    }
    ns = { fR, fG, fB, bR, bG, bB, fl: style.modifiers ? encodeModifiers(style.modifiers) : 0 };
  }
  let x = 0;
  for (const grapheme of graphemes) {
    if (x >= width)
      break;
    x += setStyledGrapheme(surface, x, 0, grapheme, style, ns);
  }
  return surface;
}
function lineWithInheritedBackground(line, style) {
  if (style.bg == null && style.bgRGB == null || line.width === 0)
    return line;
  const result = line.clone();
  const packedSurface = isPackedSurface(result) ? result : void 0;
  const bgHex = resolvedColorHex(style.bg);
  const rgb2 = packedSurface ? style.bgRGB ?? resolvedColorRgb(style.bg) ?? (bgHex ? parseHex(bgHex) : void 0) : void 0;
  if (packedSurface && rgb2) {
    const [bgR, bgG, bgB] = rgb2;
    const buf = packedSurface.buffer;
    for (let i = 0; i < result.width; i++) {
      const off = i * CELL_STRIDE;
      const flags = buf[off + OFF_FLAGS] ?? 0;
      const alpha = buf[off + OFF_ALPHA] ?? 0;
      if (flags & FLAG_EMPTY)
        continue;
      if (alpha & FLAG_BG_SET)
        continue;
      buf[off + 5] = bgR;
      buf[off + 6] = bgG;
      buf[off + 7] = bgB;
      buf[off + OFF_ALPHA] = alpha | FLAG_BG_SET;
    }
    packedSurface.markAllDirty();
    return result;
  }
  for (let x = 0; x < result.width; x++) {
    const cell = result.get(x, 0);
    if (cell.empty)
      continue;
    result.set(x, 0, {
      ...cell,
      bg: cell.bg ?? style.bg,
      bgRGB: cell.bgRGB ?? style.bgRGB,
      empty: false
    });
  }
  return result;
}
function surfaceRows(surface, maxWidth) {
  const width = maxWidth != null ? Math.max(0, Math.min(surface.width, maxWidth)) : surface.width;
  if (surface.height <= 0)
    return [createSurface(width, 1)];
  const rows = [];
  for (let y = 0; y < surface.height; y++) {
    const row = createSurface(width, 1);
    if (width > 0)
      row.blit(surface, 0, 0, 0, y, width, 1);
    rows.push(row);
  }
  return rows;
}
function contentLines(content, maxWidth) {
  if (typeof content === "string") {
    return content.split("\n").map((line) => lineSurface(maxWidth != null ? clipToWidth2(line, maxWidth) : line));
  }
  return surfaceRows(content, maxWidth);
}

// node_modules/@flyingrobots/bijou-tui/dist/design-language.js
var TUI_SPACING = {
  /** Smallest layout unit in a character grid. */
  cell: 1,
  /** Preferred structural rhythm for sections and outer spacing. */
  rhythm: 2,
  /** Tight inline gap used inside compact controls. */
  inlineGap: 1,
  /** Preferred edge inset for roomy overlays. */
  overlayMargin: 2,
  /** Minimum edge inset for compact viewports. */
  compactOverlayMargin: 1,
  /** Default gap between stacked transient notifications. */
  notificationGap: 1
};
var COMPACT_VIEWPORT_WIDTH = 52;
var COMPACT_VIEWPORT_HEIGHT = 16;
function normalizeNonNegativeInt(value, fallback) {
  return sanitizeNonNegativeInt(value, fallback);
}
function isCompactViewport(width, height) {
  return sanitizeNonNegativeInt(width, 0) < COMPACT_VIEWPORT_WIDTH || sanitizeNonNegativeInt(height, 0) < COMPACT_VIEWPORT_HEIGHT;
}
function resolveOverlayMargin(width, height, margin) {
  return normalizeNonNegativeInt(margin, isCompactViewport(width, height) ? TUI_SPACING.compactOverlayMargin : TUI_SPACING.overlayMargin);
}
function resolveNotificationGap(gap) {
  return normalizeNonNegativeInt(gap, TUI_SPACING.notificationGap);
}
function clampCenteredPosition(totalSize, itemSize, preferredInset) {
  const centered = Math.floor((totalSize - itemSize) / 2);
  const max = Math.max(0, totalSize - itemSize);
  if (max >= preferredInset * 2) {
    return Math.min(max - preferredInset, Math.max(preferredInset, centered));
  }
  return Math.max(0, Math.min(max, centered));
}

// node_modules/@flyingrobots/bijou-tui/dist/icon-presentation.js
var TEXT_PRESENTATION_SELECTOR2 = "\uFE0E";
function forceTextPresentation2(icon) {
  return `${icon}${TEXT_PRESENTATION_SELECTOR2}`;
}

// node_modules/@flyingrobots/bijou-tui/dist/overlay.part05.js
function renderBoxSurface(lines, borderStyle, fillStyle, innerWidthOverride) {
  const paintedBorderStyle = withFallbackBackground(borderStyle, fillStyle);
  const innerWidth = innerWidthOverride ?? lines.reduce((max, line) => Math.max(max, line.width), 0);
  const width = innerWidth + 4;
  const height = lines.length + 2;
  const surface = createSurface(width, height);
  setStyledCell(surface, 0, 0, BORDER.tl, paintedBorderStyle);
  for (let x = 1; x < width - 1; x++)
    setStyledCell(surface, x, 0, BORDER.h, paintedBorderStyle);
  setStyledCell(surface, width - 1, 0, BORDER.tr, paintedBorderStyle);
  setStyledCell(surface, 0, height - 1, BORDER.bl, paintedBorderStyle);
  for (let x = 1; x < width - 1; x++)
    setStyledCell(surface, x, height - 1, BORDER.h, paintedBorderStyle);
  setStyledCell(surface, width - 1, height - 1, BORDER.br, paintedBorderStyle);
  for (const [index, sourceLine] of lines.entries()) {
    const y = index + 1;
    setStyledCell(surface, 0, y, BORDER.v, paintedBorderStyle);
    for (let x = 1; x < width - 1; x++)
      setStyledCell(surface, x, y, " ", fillStyle);
    setStyledCell(surface, width - 1, y, BORDER.v, paintedBorderStyle);
    const line = lineWithInheritedBackground(sourceLine, fillStyle);
    if (line.width > 0 && innerWidth > 0) {
      surface.blit(line, 2, y, 0, 0, Math.min(line.width, innerWidth), 1);
    }
  }
  return surface;
}
function modal(options) {
  const { title, body, hint, screenWidth, screenHeight, ctx } = options;
  const lines = [];
  if (title != null) {
    lines.push(lineSurface(title, ctx ? { modifiers: ["bold"] } : {}), createSurface(0, 1));
  }
  lines.push(...contentLines(body));
  if (hint != null) {
    lines.push(createSurface(0, 1));
    if (typeof hint === "string") {
      lines.push(lineSurface(hint, styleFromToken(ctx?.semantic("muted"), ctx)));
    } else {
      lines.push(...surfaceRows(hint));
    }
  }
  const surface = renderBoxSurface(lines, styleFromToken(options.borderToken, ctx), backgroundStyleFromToken(options.bgToken, ctx), options.width != null ? Math.max(0, options.width - 4) : void 0);
  const margin = resolveOverlayMargin(screenWidth, screenHeight, options.margin);
  const row = clampCenteredPosition(screenHeight, surface.height, margin);
  const col = clampCenteredPosition(screenWidth, surface.width, margin);
  return { content: overlayContentFromSurface(surface, ctx), surface, row, col };
}
var TOAST_ICONS = {
  success: forceTextPresentation2("\u2714"),
  // ✔
  error: forceTextPresentation2("\u2718"),
  // ✘
  info: forceTextPresentation2("\u2139")
  // ℹ
};

// node_modules/@flyingrobots/bijou-tui/dist/overlay.part09.js
function surfaceFromContent(content) {
  const lines = content.split("\n");
  const width = Math.max(1, ...lines.map((line) => visibleLength(line)));
  const height = Math.max(1, lines.length);
  return parseAnsiToSurface(content, width, height);
}

// node_modules/@flyingrobots/bijou-tui/dist/overlay.part02.js
function compositeSurface(background, overlays, options) {
  const result = background.clone();
  return compositeSurfaceInto(result, result, overlays, options);
}
function compositeSurfaceInto(background, target, overlays, options) {
  if (target !== background) {
    target.clear();
    target.blit(background, 0, 0);
  }
  if (options?.dim) {
    const packed = isPackedSurface(target);
    if (packed) {
      const buf = target.buffer;
      const size = target.width * target.height;
      for (let i = 0; i < size; i++) {
        const off = i * CELL_STRIDE;
        const flags = buf[off + OFF_FLAGS] ?? 0;
        if (flags & FLAG_EMPTY)
          continue;
        if ((buf[off] ?? 0) === 32 && (buf[off + 1] ?? 0) === 0)
          continue;
        buf[off + OFF_FLAGS] = flags | FLAG_DIM;
      }
      target.markAllDirty();
    } else {
      for (let y = 0; y < target.height; y++) {
        for (let x = 0; x < target.width; x++) {
          const cell = target.get(x, y);
          if (cell.empty || cell.char === " ")
            continue;
          const modifiers = cell.modifiers ?? [];
          if (!modifiers.includes("dim")) {
            target.set(x, y, { ...cell, modifiers: [...modifiers, "dim"], empty: false });
          }
        }
      }
    }
  }
  for (const overlay of overlays) {
    target.blit(overlay.surface ?? surfaceFromContent(overlay.content), overlay.col, overlay.row);
  }
  return target;
}

// node_modules/@flyingrobots/bijou-tui/dist/overlay.part08.js
function resolveDrawerDimensions(options, region) {
  if (options.anchor === "top" || options.anchor === "bottom") {
    const anchor2 = options.anchor;
    const heightRaw = options.height;
    if (!Number.isFinite(heightRaw)) {
      throw new Error(`drawer(): "height" is required for anchor "${anchor2}"`);
    }
    const height2 = clamp2(Math.floor(heightRaw), 0, region.height);
    const width2 = region.width;
    const col2 = region.col;
    const row2 = anchor2 === "top" ? region.row : region.row + region.height - height2;
    return { width: width2, height: height2, row: Math.max(region.row, row2), col: col2 };
  }
  const anchor = options.anchor ?? "right";
  const widthRaw = options.width;
  if (typeof widthRaw !== "number" || !Number.isFinite(widthRaw)) {
    throw new Error(`drawer(): "width" is required for anchor "${anchor}"`);
  }
  const width = clamp2(Math.floor(widthRaw), 0, region.width);
  const height = region.height;
  const row = region.row;
  const col = anchor === "left" ? region.col : region.col + region.width - width;
  return { width, height, row, col: Math.max(region.col, col) };
}
function clampRegion(region, screenWidth, screenHeight) {
  const sw = Math.floor(screenWidth);
  const sh = Math.floor(screenHeight);
  if (region == null) {
    return {
      row: 0,
      col: 0,
      width: Math.floor(Math.max(0, sw)),
      height: Math.floor(Math.max(0, sh))
    };
  }
  const row = Math.floor(clamp2(region.row, 0, Math.max(0, sh)));
  const col = Math.floor(clamp2(region.col, 0, Math.max(0, sw)));
  const maxWidth = Math.max(0, sw - col);
  const maxHeight = Math.max(0, sh - row);
  return {
    row,
    col,
    width: Math.floor(clamp2(region.width, 0, maxWidth)),
    height: Math.floor(clamp2(region.height, 0, maxHeight))
  };
}
function clamp2(value, min, max) {
  return Math.max(min, Math.min(max, value));
}

// node_modules/@flyingrobots/bijou-tui/dist/overlay.part07.js
function drawer(options) {
  const { content, screenWidth, screenHeight, title, ctx } = options;
  const region = clampRegion(options.region, screenWidth, screenHeight);
  const dims = resolveDrawerDimensions(options, region);
  const { width, height, row, col } = dims;
  const innerWidth = Math.max(0, width - 4);
  const fillStyle = backgroundStyleFromToken(options.bgToken, ctx);
  const borderStyle = withFallbackBackground(styleFromToken(options.borderToken, ctx), fillStyle);
  const titleStyle = ctx ? { modifiers: ["bold"] } : {};
  const surface = createSurface(width, height);
  if (width === 0 || height === 0) {
    return { content: overlayContentFromSurface(surface, ctx), surface, row, col };
  }
  for (let x = 0; x < width; x++) {
    const topChar = x === 0 ? BORDER.tl : x === width - 1 ? BORDER.tr : BORDER.h;
    setStyledCell(surface, x, 0, topChar, borderStyle);
    if (height > 1) {
      const bottomChar = x === 0 ? BORDER.bl : x === width - 1 ? BORDER.br : BORDER.h;
      setStyledCell(surface, x, height - 1, bottomChar, borderStyle);
    }
  }
  if (title != null && width > 2) {
    const titleLine = lineSurface(title, titleStyle);
    const spanWidth = Math.min(width - 2, titleLine.width + 2);
    const startX = 1 + Math.max(0, Math.floor((width - 2 - spanWidth) / 2));
    setStyledCell(surface, startX, 0, " ", borderStyle);
    const mergedTitleStyle = mergeStyles(borderStyle, titleStyle);
    for (let x = 0; x < Math.min(titleLine.width, Math.max(0, spanWidth - 2)); x++) {
      setStyledCell(surface, startX + 1 + x, 0, titleLine.get(x, 0).char, mergedTitleStyle);
    }
    if (spanWidth >= 2) {
      setStyledCell(surface, startX + spanWidth - 1, 0, " ", borderStyle);
    }
  }
  const rows = contentLines(content, innerWidth);
  const availableHeight = Math.max(0, height - 2);
  for (let i = 0; i < availableHeight; i++) {
    const y = i + 1;
    if (width >= 1)
      setStyledCell(surface, 0, y, BORDER.v, borderStyle);
    for (let x = 1; x < Math.max(1, width - 1); x++) {
      if (x < width - 1)
        setStyledCell(surface, x, y, " ", fillStyle);
    }
    if (width >= 2)
      setStyledCell(surface, width - 1, y, BORDER.v, borderStyle);
    const line = lineWithInheritedBackground(rows[i] ?? createSurface(0, 1), fillStyle);
    if (line.width > 0 && innerWidth > 0 && width >= 4) {
      surface.blit(line, 2, y, 0, 0, Math.min(line.width, innerWidth), 1);
    }
  }
  return {
    content: overlayContentFromSurface(surface, ctx),
    surface,
    row,
    col
  };
}

// node_modules/@flyingrobots/bijou-tui/dist/app-frame-i18n.js
var FRAME_I18N_NAMESPACE = "bijou.shell";
var FRAME_I18N_CATALOG = {
  namespace: FRAME_I18N_NAMESPACE,
  entries: [
    message("key.group.frame", "Frame"),
    message("key.group.dock", "Dock"),
    message("key.group.scroll", "Scroll"),
    message("key.group.shell", "Shell"),
    message("key.toggleHelp", "Toggle help"),
    message("key.togglePerfHud", "Toggle perf HUD"),
    message("key.prevTab", "Previous tab"),
    message("key.nextTab", "Next tab"),
    message("key.nextPane", "Next pane"),
    message("key.prevPane", "Previous pane"),
    message("key.search", "Search"),
    message("key.openPalette", "Open command palette"),
    message("key.toggleThemeMode", "Toggle theme mode"),
    message("key.toggleMinimize", "Fold/unfold pane"),
    message("key.toggleMaximize", "Full-screen pane"),
    message("key.dockUp", "Move pane up"),
    message("key.dockDown", "Move pane down"),
    message("key.dockLeft", "Move pane left"),
    message("key.dockRight", "Move pane right"),
    message("key.scrollDown", "Scroll down"),
    message("key.scrollUp", "Scroll up"),
    message("key.pageDown", "Page down"),
    message("key.pageUp", "Page up"),
    message("key.top", "Top"),
    message("key.bottom", "Bottom"),
    message("key.scrollLeft", "Scroll left"),
    message("key.scrollRight", "Scroll right"),
    message("key.settings", "Settings"),
    message("key.notifications", "Notifications"),
    message("palette.title", "Command Palette"),
    message("palette.hint", "Enter select \u2022 Esc close"),
    message("search.title", "Search"),
    message("perfHud.title", "Perf HUD"),
    message("settings.title", "Settings"),
    message("settings.footer", "F2/Esc close \u2022 \u2191/\u2193 rows \u2022 Enter toggle \u2022 / search \u2022 q quit"),
    message("settings.section.shell", "Shell"),
    message("settings.shellTheme.label", "Shell theme"),
    message("settings.shellTheme.description", "Current theme: {theme}. Options: {options}."),
    message("settings.shellTheme.feedback", "Shell theme set to {theme}."),
    message("settings.shellTheme.modeUnsupported", "Shell theme {theme} has no alternate mode."),
    message("notifications.title", "Notifications"),
    message("notifications.footer", "Shift+N close \u2022 f filter \u2022 j/k scroll \u2022 q quit"),
    message("notifications.cue.liveArchived", "notices:{liveCount}+{archivedCount}"),
    message("notifications.cue.liveOnly", "notices:{liveCount}"),
    message("notifications.cue.archivedOnly", "notices:{archivedCount}"),
    message("notifications.filter.all", "All"),
    message("notifications.filter.actionable", "Actionable"),
    message("notifications.summary.liveArchived", "Live: {liveCount} \u2022 Archived: {archivedCount}"),
    message("notifications.summary.filter", "Filter: {filter}"),
    message("notifications.currentStack", "Current stack"),
    message("notifications.history.range.empty", "0 items"),
    message("notifications.history.range.window", "{start}-{end} of {total}"),
    message("notifications.history.title", "History \u2022 {filter} \u2022 {range}"),
    message("notifications.history.empty", "No archived notifications for {filter} yet."),
    message("notifications.history.action", "Action: {label}"),
    message("help.title", "Keyboard Help"),
    message("help.hint", "j/k scroll \u2022 d/u page \u2022 g/G top/bottom \u2022 mouse wheel \u2022 ?/Esc close"),
    message("help.group.general", "General"),
    message("help.group.help", "Help"),
    message("help.group.settings", "Settings"),
    message("help.group.notifications", "Notifications"),
    message("help.group.quit", "Quit"),
    message("help.key.closeHelp", "Close help"),
    message("help.key.closeSettings", "Close settings"),
    message("help.key.previousRow", "Previous row"),
    message("help.key.nextRow", "Next row"),
    message("help.key.activateSetting", "Activate setting"),
    message("help.key.closeNotifications", "Close notification center"),
    message("help.key.cycleFilter", "Cycle filter"),
    message("help.key.quit", "Quit"),
    message("help.key.stay", "Stay"),
    message("quit.title", "Quit?"),
    message("quit.body", "Quit this app?"),
    message("quit.footer", "Y Quit \u2022 N Stay"),
    message("mode.normal", "NORMAL"),
    message("mode.palette", "PALETTE"),
    message("mode.help", "HELP"),
    message("mode.quit", "QUIT"),
    message("mode.settings", "SETTINGS"),
    message("mode.notices", "NOTICES"),
    message("mode.modal", "MODAL")
  ]
};
function message(id2, value) {
  return {
    key: { namespace: FRAME_I18N_NAMESPACE, id: id2 },
    kind: "message",
    sourceLocale: "en",
    values: { en: value }
  };
}
function interpolate(template, values) {
  return template.replace(/\{([^}]+)\}/g, (_match, rawKey) => {
    const value = values[rawKey];
    switch (typeof value) {
      case "undefined":
      case "function":
        return `{${rawKey}}`;
      case "object":
        return value === null ? "null" : JSON.stringify(value);
      case "string":
        return value;
      case "boolean":
        return value ? "true" : "false";
      case "symbol":
        return value.description ?? "Symbol()";
      case "number":
      case "bigint":
        return value.toString();
    }
  });
}
function frameMessage(i18n, id2, fallback, values = {}) {
  if (i18n == null) {
    return interpolate(fallback, values);
  }
  try {
    return i18n.t(frameKey(id2), values);
  } catch {
    return interpolate(fallback, values);
  }
}
function frameKey(id2) {
  return { namespace: FRAME_I18N_NAMESPACE, id: id2 };
}

// node_modules/@flyingrobots/bijou-tui/dist/shell-quit.js
function isShellQuitRequest(msg) {
  if (msg.alt)
    return false;
  if (msg.ctrl)
    return msg.key === "c";
  return !msg.shift && (msg.key === "q" || msg.key === "escape");
}
function isShellQuitConfirmAccept(msg) {
  if (msg.ctrl || msg.alt)
    return false;
  if (msg.key === "y" || msg.key === "Y")
    return true;
  return !msg.shift && msg.key === "enter";
}
function isShellQuitConfirmDismiss(msg) {
  if (msg.ctrl || msg.alt)
    return false;
  if (msg.key === "n" || msg.key === "N")
    return true;
  return !msg.shift && (msg.key === "escape" || msg.key === "q");
}
function textWidth(text) {
  return segmentGraphemes(text).reduce((width, grapheme) => width + Math.max(1, graphemeClusterWidth(grapheme)), 0);
}
function writeHintText(surface, x, text, style) {
  let cursor = x;
  for (const grapheme of segmentGraphemes(text)) {
    const width = Math.max(1, graphemeClusterWidth(grapheme));
    surface.set(cursor, 0, { char: grapheme, ...style, empty: false });
    for (let offset = 1; offset < width; offset++) {
      surface.set(cursor + offset, 0, { char: "", ...style, empty: false });
    }
    cursor += width;
  }
  return cursor;
}
function renderQuitHintSurface(i18n, ctx) {
  const quitLabel = frameMessage(i18n, "help.key.quit", "Quit");
  const stayLabel = frameMessage(i18n, "help.key.stay", "Stay");
  const text = `Y ${quitLabel} \u2022 N ${stayLabel}`;
  const surface = createSurface(textWidth(text), 1);
  const keyStyle = {
    fg: ctx?.semantic("accent").hex,
    fgRGB: ctx?.semantic("accent").fgRGB,
    modifiers: ["bold"]
  };
  const actionStyle = {
    fg: ctx?.semantic("primary").hex,
    fgRGB: ctx?.semantic("primary").fgRGB,
    modifiers: ["bold"]
  };
  const mutedStyle = {
    fg: ctx?.semantic("muted").hex,
    fgRGB: ctx?.semantic("muted").fgRGB
  };
  let x = 0;
  x = writeHintText(surface, x, "Y", keyStyle);
  x = writeHintText(surface, x, ` ${quitLabel}`, actionStyle);
  x = writeHintText(surface, x, " \u2022 ", mutedStyle);
  x = writeHintText(surface, x, "N", keyStyle);
  writeHintText(surface, x, ` ${stayLabel}`, actionStyle);
  return surface;
}
function renderShellQuitOverlay(screenWidth, screenHeight, i18n, ctx) {
  const title = frameMessage(i18n, "quit.title", "Quit?");
  const bodyText = frameMessage(i18n, "quit.body", "Quit this app?");
  const modalWidth = Math.min(40, Math.max(8, screenWidth - 4));
  const bodyWidth = Math.max(0, modalWidth - 4);
  return modal({
    title,
    body: stringToSurface(bodyText, bodyWidth, 1),
    hint: renderQuitHintSurface(i18n, ctx),
    borderToken: ctx?.border("primary"),
    bgToken: ctx?.surface("elevated"),
    ctx,
    width: modalWidth,
    screenWidth,
    screenHeight
  });
}

// node_modules/@flyingrobots/bijou-tui/dist/spring.part01.js
var SPRING_PRESETS = {
  /** Balanced default — smooth with a hint of bounce */
  default: { stiffness: 170, damping: 26, mass: 1, precision: 0.01 },
  /** Soft entrance — slow start, gentle settle */
  gentle: { stiffness: 120, damping: 14, mass: 1, precision: 0.01 },
  /** Playful — noticeable overshoot and bounce */
  wobbly: { stiffness: 180, damping: 12, mass: 1, precision: 0.01 },
  /** Quick snap — fast with minimal overshoot */
  stiff: { stiffness: 210, damping: 20, mass: 1, precision: 0.01 },
  /** Heavy — deliberate, weighty motion */
  slow: { stiffness: 280, damping: 60, mass: 1, precision: 0.01 },
  /** Very heavy — thick, viscous feel */
  molasses: { stiffness: 280, damping: 120, mass: 1, precision: 0.01 }
};
function springStep(state, target, config, dt) {
  const { stiffness, damping, mass, precision } = config;
  const displacement = state.value - target;
  const springForce = -stiffness * displacement;
  const dampingForce = -damping * state.velocity;
  const acceleration = (springForce + dampingForce) / mass;
  const velocity = state.velocity + acceleration * dt;
  const value = state.value + velocity * dt;
  const done = Math.abs(velocity) < precision && Math.abs(value - target) < precision;
  return { value: done ? target : value, velocity: done ? 0 : velocity, done };
}
function createSpringState(value) {
  return { value, velocity: 0, done: false };
}
function resolveSpringConfig(config) {
  if (config === void 0)
    return SPRING_PRESETS.default;
  if (typeof config === "string")
    return SPRING_PRESETS[config];
  return { ...SPRING_PRESETS.default, ...config };
}
var EASINGS = {
  /** Linear interpolation (no easing). */
  linear: (t) => t,
  /** Quadratic ease-in (accelerating). */
  easeIn: (t) => t * t,
  /** Quadratic ease-out (decelerating). */
  easeOut: (t) => t * (2 - t),
  /** Quadratic ease-in-out (accelerate then decelerate). */
  easeInOut: (t) => t < 0.5 ? 2 * t * t : -1 + (4 - 2 * t) * t,
  /** Cubic ease-in (accelerating). */
  easeInCubic: (t) => t * t * t,
  /** Cubic ease-out (decelerating). */
  easeOutCubic: (t) => --t * t * t + 1,
  /** Cubic ease-in-out (accelerate then decelerate). */
  easeInOutCubic: (t) => t < 0.5 ? 4 * t * t * t : (t - 1) * (2 * t - 2) * (2 * t - 2) + 1,
  /** Quartic ease-in (accelerating). */
  easeInQuart: (t) => t * t * t * t,
  /** Quartic ease-out (decelerating). */
  easeOutQuart: (t) => 1 - --t * t * t * t,
  /** Quartic ease-in-out (accelerate then decelerate). */
  easeInOutQuart: (t) => t < 0.5 ? 8 * t * t * t * t : 1 - 8 * --t * t * t * t
};

// node_modules/@flyingrobots/bijou-tui/dist/spring.part02.js
function tweenStep(state, config, dtMs) {
  const elapsed = Math.min(state.elapsed + dtMs, config.duration);
  const t = config.duration > 0 ? elapsed / config.duration : 1;
  const eased = config.ease(t);
  const value = config.from + (config.to - config.from) * eased;
  const done = elapsed >= config.duration;
  return { value: done ? config.to : value, elapsed, done };
}
function createTweenState(from) {
  return { value: from, elapsed: 0, done: false };
}
function resolveTweenConfig(config) {
  return {
    from: config.from ?? 0,
    to: config.to ?? 1,
    duration: config.duration,
    ease: config.ease ?? EASINGS.easeOutCubic
  };
}

// node_modules/@flyingrobots/bijou-tui/dist/surface-layout.js
function proseSurface(content, options) {
  const finiteWidth = Number.isFinite(options.width) ? options.width : 1;
  const width = Math.max(1, Math.floor(finiteWidth));
  const wrapped = wrapToWidth(content, width);
  const text = wrapped.join("\n");
  const height = Math.max(1, wrapped.length);
  return parseAnsiToSurface(text, width, height);
}

// node_modules/@flyingrobots/bijou-tui/dist/collection-surface.js
var PRESERVE_BG_MASK = {
  ...FULL_MASK,
  bg: false
};
var MARQUEE_CACHE_LIMIT = 128;
var marqueeLineCache = /* @__PURE__ */ new Map();
function rowInsetForWidth(width) {
  return width >= 3 ? 1 : 0;
}
function collectionRowsSurface(lines, options) {
  const safeWidth = sanitizePositiveInt(options.width, 1);
  const height = Math.max(1, lines.length);
  const startCol = rowInsetForWidth(safeWidth);
  const innerWidth = Math.max(1, safeWidth - startCol * 2);
  const selectedBg = resolveSelectedRowBg(options.ctx);
  const surface = createSurface(safeWidth, height, { char: " ", empty: false });
  for (let row = 0; row < lines.length; row++) {
    const selected = row === options.selectedRowIndex;
    const paintSelectedBg = selected && selectedBg != null;
    if (paintSelectedBg) {
      surface.fill({ char: " ", bg: selectedBg, empty: false }, 0, row, safeWidth, 1);
    }
    const lineText = resolveRowText(lines[row] ?? "", innerWidth, selected, options.selectedRowOverflow);
    const lineSurface2 = parseAnsiToSurface(lineText, innerWidth, 1);
    surface.blit(lineSurface2, startCol, row, 0, 0, innerWidth, 1, paintSelectedBg ? PRESERVE_BG_MASK : FULL_MASK);
  }
  return surface;
}
function resolveRowText(line, innerWidth, selected, overflow) {
  if (!selected || overflow == null || overflow === "clip") {
    return clipToWidth2(line, innerWidth);
  }
  return marqueeToWidth(line, innerWidth, overflow);
}
function marqueeToWidth(line, width, options) {
  if (width <= 0)
    return "";
  const cached = getCachedMarqueeLine(line);
  if (cached.visibleWidth <= width)
    return clipToWidth2(line, width);
  const overflow = cached.visibleWidth - width;
  const stepMs = Math.max(1, Math.floor(options.stepMs ?? 220));
  const startPauseSteps = Math.max(1, Math.round(Math.max(0, options.startDelayMs ?? 700) / stepMs));
  const endPauseSteps = Math.max(1, Math.round(Math.max(0, options.endDelayMs ?? 900) / stepMs));
  const forwardSteps = overflow;
  const reverseSteps = Math.max(0, overflow - 1);
  const cycleLength = startPauseSteps + forwardSteps + endPauseSteps + reverseSteps;
  const stepIndex = Math.floor(Math.max(0, options.elapsedMs) / stepMs) % cycleLength;
  const offset = stepIndex < startPauseSteps ? 0 : stepIndex < startPauseSteps + forwardSteps ? stepIndex - startPauseSteps + 1 : stepIndex < startPauseSteps + forwardSteps + endPauseSteps ? overflow : overflow - 1 - (stepIndex - startPauseSteps - forwardSteps - endPauseSteps);
  return cached.cells.slice(offset, offset + width).join("");
}
function resolveSelectedRowBg(ctx) {
  return ctx?.surface("elevated").bg ?? ctx?.surface("secondary").bg ?? ctx?.surface("muted").bg;
}
function getCachedMarqueeLine(line) {
  const cached = marqueeLineCache.get(line);
  if (cached != null) {
    marqueeLineCache.delete(line);
    marqueeLineCache.set(line, cached);
    return cached;
  }
  const visibleWidth = visibleLength(line);
  const next = {
    visibleWidth,
    cells: tokenizeAnsi(line, visibleWidth)
  };
  marqueeLineCache.set(line, next);
  if (marqueeLineCache.size > MARQUEE_CACHE_LIMIT) {
    const oldestKey = marqueeLineCache.keys().next().value;
    if (typeof oldestKey === "string") {
      marqueeLineCache.delete(oldestKey);
    }
  }
  return next;
}

// node_modules/@flyingrobots/bijou-tui/dist/notification-card.js
var TONE_ICONS = {
  INFO: forceTextPresentation2("\u2139"),
  SUCCESS: forceTextPresentation2("\u2714"),
  WARNING: forceTextPresentation2("\u26A0"),
  ERROR: forceTextPresentation2("\u2718")
};
var TONE_BORDER_KEYS = {
  INFO: "primary",
  SUCCESS: "success",
  WARNING: "warning",
  ERROR: "error"
};
function measureTextWidth(item, screenWidth) {
  const available = Math.max(18, screenWidth - 7);
  if (item.width != null) {
    return Math.max(18, Math.min(available, item.width));
  }
  const titleWidth = visibleLength(item.title);
  const messageWidth = visibleLength(item.message);
  const buttonWidth = item.action == null ? 0 : visibleLength(item.action.label) + 6;
  const base = Math.max(titleWidth + 8, messageWidth + 2, buttonWidth + 2);
  if (item.variant === "INLINE") {
    const target = Math.max(base + 8, Math.floor(screenWidth * 0.66));
    return Math.min(available, Math.max(28, target));
  }
  return Math.min(available, Math.max(26, Math.min(52, base + 6)));
}
function renderNotificationSurface(item, options, focused) {
  const ctx = options.ctx;
  const textWidth2 = measureTextWidth(item, resolveRegion(options).width);
  const mutedStyle = tokenToCellStyle(ctx?.semantic("muted"));
  const titleStyle = withModifiers({}, ["bold"]);
  const iconStyle = tokenToCellStyle(ctx?.semantic(toneSemanticKey(item.tone)));
  const accentStyle = tokenToCellStyle(item.accentToken ?? ctx?.border(TONE_BORDER_KEYS[item.tone]));
  const backgroundStyle = tokenToCellStyle(item.bgToken ?? defaultBgToken(ctx));
  const closeSurface = createSegmentSurface([{ text: "\u2715", style: mutedStyle }]);
  const icon = TONE_ICONS[item.tone];
  const overflow = item.overflow;
  const rows = [];
  let actionRect;
  if (item.variant === "INLINE") {
    const left = createSegmentSurface([
      { text: icon, style: iconStyle },
      { text: " " },
      { text: item.title, style: titleStyle },
      ...item.message.length > 0 ? [
        { text: " " },
        { text: item.message, style: mutedStyle }
      ] : []
    ]);
    rows.push(...composeColumnRows(left, closeSurface, textWidth2, overflow));
  } else {
    const titleLeft = createSegmentSurface([
      { text: icon, style: iconStyle },
      { text: " " },
      { text: item.title, style: titleStyle }
    ]);
    rows.push(...composeColumnRows(titleLeft, closeSurface, textWidth2, overflow));
    if (item.message.length > 0) {
      const messageSurface = createSegmentSurface([{ text: item.message, style: mutedStyle }]);
      rows.push(...standaloneRows(messageSurface, textWidth2, overflow));
    }
    if (item.variant === "ACTIONABLE") {
      rows.push(createBlankLineSurface(textWidth2));
      const actionLabel = item.action == null ? "Dismiss" : focused ? `[ ${item.action.label} ]` : `  ${item.action.label}  `;
      const actionStyle = focused ? withModifiers({}, ["bold"]) : {};
      const actionRows = standaloneRows(createSegmentSurface([{ text: actionLabel, style: actionStyle }]), textWidth2, overflow);
      actionRect = {
        row: rows.length,
        col: 2,
        width: textWidth2,
        height: actionRows.length
      };
      rows.push(...actionRows);
    }
    if (item.variant === "TOAST") {
      rows.push(createBlankLineSurface(textWidth2));
      const timestampSurface = createSegmentSurface([{ text: formatTimeLabel(item.createdAtMs), style: mutedStyle }]);
      rows.push(...standaloneRows(timestampSurface, textWidth2, overflow));
    }
  }
  const contentRows = rows.length === 0 ? [createBlankLineSurface(textWidth2)] : rows;
  const cardWidth = textWidth2 + 3;
  const cardHeight = contentRows.length;
  const card = createSurface(cardWidth, cardHeight, {
    char: " ",
    fg: backgroundStyle.fg,
    bg: backgroundStyle.bg,
    modifiers: backgroundStyle.modifiers ? [...backgroundStyle.modifiers] : void 0,
    empty: false
  });
  const cardPacked = isPackedSurface(card);
  for (let y = 0; y < contentRows.length; y++) {
    const contentRow = contentRows[y];
    if (contentRow === void 0) {
      continue;
    }
    const accentRgb = cardPacked ? (() => {
      const accentHex = resolvedColorHex2(accentStyle.fg);
      return accentStyle.fgRGB ?? resolvedColorRgb2(accentStyle.fg) ?? (accentHex ? parseHex(accentHex) : void 0);
    })() : void 0;
    if (accentRgb) {
      const [fR, fG, fB] = accentRgb;
      let bR = -1, bG = 0, bB = 0;
      const backgroundHex = resolvedColorHex2(backgroundStyle.bg);
      const bgRgb = backgroundStyle.bgRGB ?? resolvedColorRgb2(backgroundStyle.bg) ?? (backgroundHex ? parseHex(backgroundHex) : void 0);
      if (bgRgb) {
        [bR, bG, bB] = bgRgb;
      }
      card.setRGB(0, y, "\u258E", fR, fG, fB, bR, bG, bB, encodeModifiers(accentStyle.modifiers));
    } else {
      card.set(0, y, {
        char: "\u258E",
        fg: accentStyle.fg,
        bg: backgroundStyle.bg,
        fgRGB: accentStyle.fgRGB,
        bgRGB: backgroundStyle.bgRGB,
        modifiers: accentStyle.modifiers ? [...accentStyle.modifiers] : void 0,
        empty: false
      });
    }
    card.blit(contentRow, 2, y, 0, 0, contentRow.width, 1, {
      char: true,
      fg: true,
      bg: false,
      modifiers: true,
      alpha: true
    });
  }
  return {
    item,
    surface: card,
    dismissRect: {
      row: 0,
      col: Math.max(0, card.width - 2),
      width: 1,
      height: 1
    },
    actionRect
  };
}

// node_modules/@flyingrobots/bijou-tui/dist/notification-stack.js
function sortForPlacement(items, placement) {
  const ordered = [...items].sort((left, right) => right.createdAtMs - left.createdAtMs || right.id - left.id);
  return placementSortSign(placement) === "bottom" ? ordered.reverse() : ordered;
}
function placementSortSign(placement) {
  switch (placement) {
    case "UPPER_LEFT":
    case "UPPER_RIGHT":
    case "TOP_CENTER":
      return "top";
    case "LOWER_LEFT":
    case "LOWER_RIGHT":
    case "BOTTOM_CENTER":
      return "bottom";
    case "CENTER":
      return "center";
  }
}
function anchoredCol(placement, width, screenWidth, margin) {
  switch (placement) {
    case "UPPER_LEFT":
    case "LOWER_LEFT":
      return margin;
    case "UPPER_RIGHT":
    case "LOWER_RIGHT":
      return Math.max(margin, screenWidth - width - margin);
    case "TOP_CENTER":
    case "BOTTOM_CENTER":
    case "CENTER":
      return Math.max(0, Math.floor((screenWidth - width) / 2));
  }
}
function applyAnimationOffset(placement, width, height, margin, progress) {
  const remaining = 1 - progress;
  const slideX = Math.round(remaining * (width + margin));
  const slideY = Math.round(remaining * (height + margin));
  switch (placement) {
    case "UPPER_LEFT":
    case "LOWER_LEFT":
      return { rowDelta: 0, colDelta: -slideX };
    case "UPPER_RIGHT":
    case "LOWER_RIGHT":
      return { rowDelta: 0, colDelta: slideX };
    case "TOP_CENTER":
      return { rowDelta: -slideY, colDelta: 0 };
    case "BOTTOM_CENTER":
      return { rowDelta: slideY, colDelta: 0 };
    case "CENTER":
      return { rowDelta: -slideY, colDelta: 0 };
  }
}
function createRenderEntry(item, options, focusedId) {
  return renderNotificationSurface(item, options, focusedId === item.id);
}
function prepareRenderEntriesById(items, options, focusedId) {
  const prepared = /* @__PURE__ */ new Map();
  for (const item of items) {
    prepared.set(item.id, createRenderEntry(item, options, focusedId));
  }
  return prepared;
}
function selectVisibleNotificationIds(state, options, preparedEntries = prepareRenderEntriesById(state.items, options, state.focusedId)) {
  const region = resolveRegion(options);
  const margin = resolveOverlayMargin(region.width, region.height, options.margin);
  const gap = resolveNotificationGap(options.gap);
  const availableHeight = Math.max(1, region.height - margin * 2);
  const grouped = /* @__PURE__ */ new Map();
  for (const item of state.items) {
    const placementItems = grouped.get(item.placement) ?? [];
    placementItems.push(item);
    grouped.set(item.placement, placementItems);
  }
  const visibleIds = /* @__PURE__ */ new Set();
  for (const items of grouped.values()) {
    const newestFirst = [...items].sort((left, right) => right.createdAtMs - left.createdAtMs || right.id - left.id);
    let usedHeight = 0;
    let keptCount = 0;
    for (const item of newestFirst) {
      const entry = preparedEntries.get(item.id);
      if (entry === void 0)
        continue;
      const required = entry.surface.height + (keptCount > 0 ? gap : 0);
      if (keptCount === 0 || usedHeight + required <= availableHeight) {
        visibleIds.add(item.id);
        usedHeight += required;
        keptCount++;
      }
    }
  }
  return visibleIds;
}
function trimNotificationsToViewport(state, options, nowMs) {
  const visibleIds = selectVisibleNotificationIds(state, options);
  const keptItems = state.items.filter((item) => visibleIds.has(item.id));
  if (keptItems.length === state.items.length) {
    const focusedId = normalizeFocusedId(keptItems, state.focusedId);
    return focusedId === state.focusedId ? state : { ...state, focusedId };
  }
  const evictedItems = state.items.filter((item) => !visibleIds.has(item.id));
  const exitStartedAtMs = nowMs ?? evictedItems.reduce((max, item) => Math.max(max, item.updatedAtMs, item.createdAtMs), 0);
  const overflowExits = [
    ...state.overflowExits,
    ...evictedItems.map((item) => ({
      ...item,
      phase: "exiting",
      progress: 1,
      updatedAtMs: exitStartedAtMs,
      exitStartedAtMs
    }))
  ].sort((left, right) => right.updatedAtMs - left.updatedAtMs || right.id - left.id);
  return {
    ...state,
    items: keptItems,
    overflowExits,
    focusedId: normalizeFocusedId(keptItems, state.focusedId)
  };
}
function renderOverflowExits(exits, placement, activeTotalHeight, region, margin, gap, preparedEntries) {
  if (exits.length === 0)
    return [];
  const rendered = [...exits].sort((left, right) => right.updatedAtMs - left.updatedAtMs || right.id - left.id).flatMap((item) => preparedEntries.get(item.id) ?? []);
  const entries = [];
  const mode = placementSortSign(placement);
  if (mode === "bottom") {
    let cursor2 = Math.max(margin, region.height - activeTotalHeight - margin) - gap;
    for (const entry of rendered) {
      cursor2 -= entry.surface.height;
      const baseCol = anchoredCol(placement, entry.surface.width, region.width, margin);
      const offset = applyAnimationOffset(placement, entry.surface.width, entry.surface.height, margin, entry.item.progress);
      entries.push({
        ...entry,
        row: region.row + cursor2 + offset.rowDelta,
        col: region.col + baseCol + offset.colDelta
      });
      cursor2 -= gap;
    }
    return entries;
  }
  let cursor = mode === "top" ? margin + activeTotalHeight + (activeTotalHeight > 0 ? gap : 0) : Math.max(0, Math.floor((region.height + activeTotalHeight) / 2) + gap);
  for (const entry of rendered) {
    const baseCol = anchoredCol(placement, entry.surface.width, region.width, margin);
    const offset = applyAnimationOffset(placement, entry.surface.width, entry.surface.height, margin, entry.item.progress);
    entries.push({
      ...entry,
      row: region.row + cursor + offset.rowDelta,
      col: region.col + baseCol + offset.colDelta
    });
    cursor += entry.surface.height + gap;
  }
  return entries;
}
function resolveNotificationOverlayEntries(state, options) {
  const screenWidth = Math.max(0, options.screenWidth);
  const screenHeight = Math.max(0, options.screenHeight);
  if (screenWidth <= 0 || screenHeight <= 0)
    return [];
  const region = resolveRegion(options);
  if (region.width <= 0 || region.height <= 0)
    return [];
  const margin = resolveOverlayMargin(region.width, region.height, options.margin);
  const gap = resolveNotificationGap(options.gap);
  const activePrepared = prepareRenderEntriesById(state.items, options, state.focusedId);
  const overflowPrepared = prepareRenderEntriesById(state.overflowExits, options, state.focusedId);
  const visibleIds = selectVisibleNotificationIds(state, options, activePrepared);
  const grouped = /* @__PURE__ */ new Map();
  const overflowGrouped = /* @__PURE__ */ new Map();
  for (const item of state.items) {
    if (!visibleIds.has(item.id))
      continue;
    const placementItems = grouped.get(item.placement) ?? [];
    placementItems.push(item);
    grouped.set(item.placement, placementItems);
  }
  for (const item of state.overflowExits) {
    const placementItems = overflowGrouped.get(item.placement) ?? [];
    placementItems.push(item);
    overflowGrouped.set(item.placement, placementItems);
  }
  const entries = [];
  const placements = /* @__PURE__ */ new Set([
    ...grouped.keys(),
    ...overflowGrouped.keys()
  ]);
  for (const placement of placements) {
    const items = grouped.get(placement) ?? [];
    const rendered = sortForPlacement(items, placement).flatMap((item) => activePrepared.get(item.id) ?? []);
    const totalHeight = rendered.reduce((sum, entry) => sum + entry.surface.height, 0) + Math.max(0, rendered.length - 1) * gap;
    const mode = placementSortSign(placement);
    let cursor = mode === "top" ? margin : mode === "bottom" ? Math.max(margin, region.height - totalHeight - margin) : Math.max(0, Math.floor((region.height - totalHeight) / 2));
    for (const entry of rendered) {
      const baseRow = cursor;
      const baseCol = anchoredCol(placement, entry.surface.width, region.width, margin);
      const offset = applyAnimationOffset(placement, entry.surface.width, entry.surface.height, margin, entry.item.progress);
      entries.push({
        ...entry,
        row: region.row + baseRow + offset.rowDelta,
        col: region.col + baseCol + offset.colDelta
      });
      cursor += entry.surface.height + gap;
    }
    entries.push(...renderOverflowExits(overflowGrouped.get(placement) ?? [], placement, totalHeight, region, margin, gap, overflowPrepared));
  }
  return entries;
}
function renderNotificationStack(state, options) {
  return resolveNotificationOverlayEntries(state, options).map((entry) => ({
    row: entry.row,
    col: entry.col,
    surface: entry.surface,
    content: options.ctx != null ? surfaceToString(entry.surface, options.ctx.style) : renderPlainSurface(entry.surface)
  }));
}

// node_modules/@flyingrobots/bijou-tui/dist/notification.part01.js
function resolvedColorRgb2(ref) {
  if (typeof ref !== "object" || ref === null || !("kind" in ref) || ref.kind !== "resolved-color" || !("rgb" in ref))
    return void 0;
  const rgb2 = ref.rgb;
  if (!Array.isArray(rgb2) || rgb2.length !== 3)
    return void 0;
  const r = rgb2[0], g = rgb2[1], b = rgb2[2];
  return typeof r === "number" && typeof g === "number" && typeof b === "number" ? [r, g, b] : void 0;
}
function resolvedColorHex2(ref) {
  if (typeof ref === "string")
    return ref;
  if (typeof ref !== "object" || ref === null || !("kind" in ref) || ref.kind !== "resolved-color")
    return void 0;
  return "hex" in ref && typeof ref.hex === "string" ? ref.hex : void 0;
}

// node_modules/@flyingrobots/bijou-tui/dist/notification.part09.js
function toneSemanticKey(tone) {
  switch (tone) {
    case "INFO":
      return "info";
    case "SUCCESS":
      return "success";
    case "WARNING":
      return "warning";
    case "ERROR":
      return "error";
  }
}
function defaultBgToken(ctx) {
  return ctx?.theme.theme.surface.overlay;
}
function formatTimeLabel(ms) {
  return new Date(ms).toLocaleTimeString("en-US", {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit"
  });
}
function tokenToCellStyle(token) {
  if (token == null)
    return {};
  return {
    fg: token.hex,
    bg: token.bg,
    ...token.fgRGB ? { fgRGB: token.fgRGB } : {},
    ...token.bgRGB ? { bgRGB: token.bgRGB } : {},
    modifiers: token.modifiers
  };
}
function withModifiers(style, modifiers) {
  const next = new Set(style.modifiers ?? []);
  for (const modifier of modifiers) {
    next.add(modifier);
  }
  return {
    ...style,
    modifiers: next.size === 0 ? void 0 : Array.from(next)
  };
}
function createSegmentSurface(segments) {
  const graphemeSegments = segments.map((segment) => ({
    graphemes: segmentGraphemes(segment.text),
    style: segment.style
  }));
  const width = graphemeSegments.reduce((sum, segment) => sum + segment.graphemes.length, 0);
  const surface = createSurface(width, 1);
  let x = 0;
  const packed = isPackedSurface(surface);
  for (const segment of graphemeSegments) {
    const s = segment.style;
    if (packed && s) {
      let fR = -1, fG = 0, fB = 0, bR = -1, bG = 0, bB = 0;
      const fgHex = resolvedColorHex2(s.fg);
      const fgRgb = s.fgRGB ?? resolvedColorRgb2(s.fg) ?? (fgHex ? parseHex(fgHex) : void 0);
      if (fgRgb) {
        [fR, fG, fB] = fgRgb;
      }
      const bgHex = resolvedColorHex2(s.bg);
      const bgRgb = s.bgRGB ?? resolvedColorRgb2(s.bg) ?? (bgHex ? parseHex(bgHex) : void 0);
      if (bgRgb) {
        [bR, bG, bB] = bgRgb;
      }
      const fl = s.modifiers ? encodeModifiers(s.modifiers) : 0;
      for (const char of segment.graphemes) {
        surface.setRGB(x, 0, char, fR, fG, fB, bR, bG, bB, fl);
        x++;
      }
    } else {
      for (const char of segment.graphemes) {
        surface.set(x, 0, {
          char,
          fg: s?.fg,
          bg: s?.bg,
          fgRGB: s?.fgRGB,
          bgRGB: s?.bgRGB,
          modifiers: s?.modifiers ? [...s.modifiers] : void 0,
          empty: false
        });
        x++;
      }
    }
  }
  return surface;
}
function createBlankLineSurface(width) {
  return createSurface(Math.max(0, width), 1);
}

// node_modules/@flyingrobots/bijou-tui/dist/notification.part02.js
var ENTER_DURATION_MS = 180;
var EXIT_DURATION_MS = 320;
var HISTORY_LIMIT = 250;
function createNotificationState() {
  return {
    items: [],
    overflowExits: [],
    history: [],
    nextId: 1
  };
}

// node_modules/@flyingrobots/bijou-tui/dist/notification.part10.js
function fitLineSurface(surface, width) {
  const safeWidth = Math.max(0, width);
  const line = createSurface(safeWidth, 1);
  if (safeWidth > 0) {
    line.blit(surface, 0, 0, 0, 0, safeWidth, 1);
  }
  return line;
}
function wrapLineSurface(surface, width) {
  const safeWidth = Math.max(1, width);
  if (surface.width === 0)
    return [createBlankLineSurface(safeWidth)];
  const rows = [];
  let offset = 0;
  while (offset < surface.width) {
    const hardEnd = Math.min(surface.width, offset + safeWidth);
    const end = hardEnd >= surface.width ? surface.width : wordBoundarySurfaceEnd(surface, offset, hardEnd);
    rows.push(sliceLineSurface(surface, offset, end, safeWidth));
    offset = hardEnd >= surface.width ? surface.width : trimLeadingSurfaceWhitespace(surface, end < hardEnd ? end + 1 : hardEnd);
  }
  return rows.length === 0 ? [createBlankLineSurface(safeWidth)] : rows;
}
function sliceLineSurface(surface, start, end, width) {
  const row = createSurface(width, 1);
  const span = Math.max(0, Math.min(surface.width, end) - start);
  if (span > 0) {
    row.blit(surface, 0, 0, start, 0, span, 1);
  }
  return row;
}
function wordBoundarySurfaceEnd(surface, start, hardEnd) {
  let breakAt = -1;
  for (let index = start; index < hardEnd; index++) {
    if (isWhitespaceSurfaceCell(surface, index)) {
      breakAt = index;
    }
  }
  return breakAt > start ? breakAt : hardEnd;
}
function trimLeadingSurfaceWhitespace(surface, start) {
  let offset = start;
  while (offset < surface.width && isWhitespaceSurfaceCell(surface, offset)) {
    offset++;
  }
  return offset;
}
function isWhitespaceSurfaceCell(surface, col) {
  return /^\s+$/.test(surface.get(col, 0).char);
}
function renderPlainSurface(surface) {
  const lines = [];
  for (let y = 0; y < surface.height; y++) {
    let line = "";
    for (let x = 0; x < surface.width; x++) {
      line += surface.get(x, y).char;
    }
    lines.push(line);
  }
  return lines.join("\n");
}
function standaloneRows(lineSurface2, width, overflow) {
  if (overflow === "truncate")
    return [fitLineSurface(lineSurface2, width)];
  return wrapLineSurface(lineSurface2, width);
}

// node_modules/@flyingrobots/bijou-tui/dist/notification.part05.js
function defaultDurationMs(variant) {
  switch (variant) {
    case "ACTIONABLE":
      return null;
    case "INLINE":
      return 5e3;
    case "TOAST":
      return 4e3;
  }
}
function focusableIds(items) {
  return items.filter((item) => item.action != null).map((item) => item.id);
}

// node_modules/@flyingrobots/bijou-tui/dist/notification.part06.js
function normalizeFocusedId(items, focusedId) {
  const focusable = focusableIds(items);
  if (focusable.length === 0)
    return void 0;
  if (focusedId != null && focusable.includes(focusedId))
    return focusedId;
  return focusable[focusable.length - 1];
}
function archiveNotifications(history, items) {
  if (items.length === 0)
    return history;
  const archived = [...items].sort((left, right) => right.updatedAtMs - left.updatedAtMs || right.id - left.id);
  return [...archived, ...history].slice(0, HISTORY_LIMIT);
}
function advanceExitRecord(item, nowMs) {
  const deltaMs = Math.max(0, nowMs - item.updatedAtMs);
  const progress = Math.max(0, item.progress - deltaMs / EXIT_DURATION_MS);
  if (progress > 0) {
    return {
      active: {
        ...item,
        progress,
        updatedAtMs: nowMs
      }
    };
  }
  return {
    archived: {
      ...item,
      progress: 0,
      updatedAtMs: nowMs
    }
  };
}
function pushNotification(state, spec, nowMs) {
  const variant = spec.variant ?? "TOAST";
  const next = {
    id: state.nextId,
    title: spec.title,
    message: spec.message ?? "",
    variant,
    tone: spec.tone ?? "INFO",
    width: spec.width,
    durationMs: spec.durationMs === void 0 ? defaultDurationMs(variant) : spec.durationMs,
    placement: spec.placement ?? "LOWER_RIGHT",
    action: spec.action,
    bgToken: spec.bgToken,
    accentToken: spec.accentToken,
    overflow: spec.overflow ?? "wrap",
    createdAtMs: nowMs,
    updatedAtMs: nowMs,
    phase: "entering",
    progress: 0
  };
  const items = [...state.items, next];
  return {
    ...state,
    items,
    nextId: state.nextId + 1,
    focusedId: normalizeFocusedId(items, next.action != null ? next.id : state.focusedId)
  };
}

// node_modules/@flyingrobots/bijou-tui/dist/notification.part08.js
function tickNotifications(state, nowMs) {
  const nextItems = [];
  const archived = [];
  const nextOverflowExits = [];
  const archivedOverflowExits = [];
  for (const item of state.items) {
    const deltaMs = Math.max(0, nowMs - item.updatedAtMs);
    if (item.phase === "entering") {
      const progress = Math.min(1, item.progress + deltaMs / ENTER_DURATION_MS);
      nextItems.push(progress >= 1 ? {
        ...item,
        phase: "visible",
        progress: 1,
        enteredAtMs: nowMs,
        updatedAtMs: nowMs
      } : {
        ...item,
        progress,
        updatedAtMs: nowMs
      });
      continue;
    }
    if (item.phase === "visible") {
      const visibleSince = item.enteredAtMs ?? item.createdAtMs;
      if (item.durationMs != null && nowMs - visibleSince >= item.durationMs) {
        nextItems.push({
          ...item,
          phase: "exiting",
          exitStartedAtMs: nowMs,
          updatedAtMs: nowMs
        });
      } else {
        nextItems.push({
          ...item,
          updatedAtMs: nowMs
        });
      }
      continue;
    }
    const result = advanceExitRecord(item, nowMs);
    if (result.active != null) {
      nextItems.push(result.active);
      continue;
    }
    if (result.archived != null) {
      archived.push(result.archived);
    }
  }
  for (const item of state.overflowExits) {
    const result = advanceExitRecord(item, nowMs);
    if (result.active != null) {
      nextOverflowExits.push(result.active);
      continue;
    }
    if (result.archived != null) {
      archivedOverflowExits.push(result.archived);
    }
  }
  return {
    ...state,
    items: nextItems,
    overflowExits: nextOverflowExits,
    history: archiveNotifications(state.history, [...archived, ...archivedOverflowExits]),
    focusedId: normalizeFocusedId(nextItems, state.focusedId)
  };
}
function notificationsNeedTick(state) {
  return state.overflowExits.length > 0 || state.items.some((item) => item.phase !== "visible" || item.durationMs != null);
}

// node_modules/@flyingrobots/bijou-tui/dist/notification.part11.js
function composeColumnRows(left, right, width, overflow) {
  const safeWidth = Math.max(1, width);
  const rightWidth = Math.min(right.width, safeWidth);
  if (overflow === "truncate") {
    const row = createSurface(safeWidth, 1);
    const leftWidth2 = Math.max(0, safeWidth - rightWidth);
    if (leftWidth2 > 0) {
      row.blit(left, 0, 0, 0, 0, leftWidth2, 1);
    }
    if (rightWidth > 0) {
      row.blit(right, safeWidth - rightWidth, 0, Math.max(0, right.width - rightWidth), 0, rightWidth, 1);
    }
    return [row];
  }
  const gap = rightWidth > 0 ? 1 : 0;
  const leftWidth = Math.max(1, safeWidth - rightWidth - gap);
  const wrappedLeft = wrapLineSurface(left, leftWidth);
  return wrappedLeft.map((rowSurface, index) => {
    const row = createSurface(safeWidth, 1);
    row.blit(rowSurface, 0, 0);
    if (index === 0 && rightWidth > 0) {
      row.blit(right, safeWidth - rightWidth, 0, Math.max(0, right.width - rightWidth), 0, rightWidth, 1);
    }
    return row;
  });
}
function resolveRegion(options) {
  const screenWidth = Math.max(0, options.screenWidth);
  const screenHeight = Math.max(0, options.screenHeight);
  if (options.region == null) {
    return { row: 0, col: 0, width: screenWidth, height: screenHeight };
  }
  return {
    row: Math.max(0, options.region.row),
    col: Math.max(0, options.region.col),
    width: Math.max(0, options.region.width),
    height: Math.max(0, options.region.height)
  };
}

// node_modules/@flyingrobots/bijou-tui/dist/animate.js
var DEFAULT_SPRING_FIXED_STEP_SECONDS = 1 / 120;
var DEFAULT_SPRING_MAX_PULSE_SECONDS = 1 / 20;
function animate(options) {
  const { from, to, immediate = false, onFrame, onComplete } = options;
  if (immediate) {
    return (emit) => {
      emit(onFrame(to));
      if (onComplete)
        emit(onComplete());
      return void 0;
    };
  }
  if (options.type === "tween") {
    return createTweenCmd(from, to, options.duration, options.ease ?? EASINGS.easeOutCubic, onFrame, onComplete);
  }
  const config = resolveSpringConfig(options.spring);
  return createSpringCmd(from, to, config, {
    fixedStepSeconds: resolvePositiveSeconds(options.fixedStepSeconds, DEFAULT_SPRING_FIXED_STEP_SECONDS),
    maxPulseSeconds: resolveMaxPulseSeconds(options.maxPulseSeconds, options.fixedStepSeconds)
  }, onFrame, onComplete);
}
function createSpringCmd(from, to, config, integration, onFrame, onComplete) {
  return (emit, caps) => new Promise((resolve) => {
    let state = createSpringState(from);
    let accumulatedSeconds = 0;
    const handle = caps.onPulse((dt) => {
      accumulatedSeconds = Math.min(integration.maxPulseSeconds, accumulatedSeconds + acceptedPulseSeconds(dt, integration.maxPulseSeconds));
      let stepped = false;
      while (accumulatedSeconds >= integration.fixedStepSeconds && !state.done) {
        state = springStep(state, to, config, integration.fixedStepSeconds);
        accumulatedSeconds -= integration.fixedStepSeconds;
        stepped = true;
      }
      if (!stepped) {
        return;
      }
      emit(onFrame(state.value));
      if (state.done) {
        handle.dispose();
        if (onComplete)
          emit(onComplete());
        resolve(void 0);
      }
    });
  });
}
function resolveMaxPulseSeconds(maxPulseSeconds, fixedStepSeconds) {
  return Math.max(resolvePositiveSeconds(maxPulseSeconds, DEFAULT_SPRING_MAX_PULSE_SECONDS), resolvePositiveSeconds(fixedStepSeconds, DEFAULT_SPRING_FIXED_STEP_SECONDS));
}
function resolvePositiveSeconds(value, fallback) {
  return value != null && Number.isFinite(value) && value > 0 ? value : fallback;
}
function acceptedPulseSeconds(dt, maxPulseSeconds) {
  if (!Number.isFinite(dt) || dt <= 0) {
    return 0;
  }
  return Math.min(dt, maxPulseSeconds);
}
function createTweenCmd(from, to, duration, ease, onFrame, onComplete) {
  const config = resolveTweenConfig({ from, to, duration, ease });
  return (emit, caps) => new Promise((resolve) => {
    let state = createTweenState(from);
    const handle = caps.onPulse((dt) => {
      state = tweenStep(state, config, dt * 1e3);
      emit(onFrame(state.value));
      if (state.done) {
        handle.dispose();
        if (onComplete)
          emit(onComplete());
        resolve(void 0);
      }
    });
  });
}

// node_modules/@flyingrobots/bijou-tui/dist/browsable-list.js
function renderBrowsableListLines(state, indicator, ctx, renderItem) {
  const pad = " ".repeat(indicator.length);
  return state.items.map((item, index) => {
    if (renderItem) {
      return renderItem({
        item,
        index,
        focused: index === state.focusIndex,
        ctx
      });
    }
    const prefix = index === state.focusIndex ? indicator : pad;
    const desc = item.description == null ? "" : ctx ? ` ${ctx.style.styled(ctx.semantic("muted"), `\u2014 ${item.description}`)}` : ` \u2014 ${item.description}`;
    return `${prefix} ${item.label}${desc}`;
  });
}
function browsableListSurface(state, options) {
  const indicator = options?.focusIndicator ?? "\u25B8";
  const lines = renderBrowsableListLines(state, indicator, options?.ctx, options?.renderItem);
  const width = options?.width != null ? Math.max(1, sanitizePositiveInt(options.width, 1)) : Math.max(1, ...lines.map((line) => visibleLength(line)));
  if (lines.length === 0) {
    return createSurface(width, Math.max(1, state.height));
  }
  const content = collectionRowsSurface(lines, {
    width,
    selectedRowIndex: state.focusIndex,
    selectedRowOverflow: options?.focusedRowOverflow,
    ctx: options?.ctx
  });
  return viewportSurface({
    width,
    height: Math.max(1, state.height),
    content,
    scrollY: state.scrollY,
    showScrollbar: options?.showScrollbar ?? false
  });
}

// node_modules/@flyingrobots/bijou-tui/dist/raster-glyph.part01.js
var DEFAULT_RASTER_GLYPH_CHARSET = " .:-=+*#%@";
var DEFAULT_RENDERER = {
  kind: "charset",
  chars: DEFAULT_RASTER_GLYPH_CHARSET,
  order: "light-to-dark"
};
var DEFAULT_THRESHOLD = 0.5;
var DEFAULT_CELL_ASPECT_RATIO = 1;
var DEFAULT_CONTRAST = 1;
var MIN_CONTRAST = 0.1;
var MAX_CONTRAST = 4;
var ORDERED_DITHER_STRENGTH = 0.2;
var BAYER_4X4 = [
  [0, 8, 2, 10],
  [12, 4, 14, 6],
  [3, 11, 1, 9],
  [15, 7, 13, 5]
];
var BRAILLE_DOT_MAP = [
  [1, 8],
  [2, 16],
  [4, 32],
  [64, 128]
];

// node_modules/@flyingrobots/bijou-tui/dist/raster-glyph.part07.js
function sanitizeCellAspectRatio(value) {
  if (value === void 0)
    return DEFAULT_CELL_ASPECT_RATIO;
  if (!Number.isFinite(value) || value <= 0)
    return DEFAULT_CELL_ASPECT_RATIO;
  return value;
}
function sanitizeZoom(value) {
  if (value === void 0)
    return 1;
  if (!Number.isFinite(value) || value <= 0)
    return 1;
  return value;
}
function sanitizePan(value) {
  if (value === void 0 || !Number.isFinite(value))
    return 0;
  return value;
}
function sanitizeContrast(value) {
  if (value === void 0 || !Number.isFinite(value) || value <= 0) {
    return DEFAULT_CONTRAST;
  }
  return clampRange(value, MIN_CONTRAST, MAX_CONTRAST);
}
function sanitizeThreshold(value) {
  if (value === void 0 || !Number.isFinite(value))
    return DEFAULT_THRESHOLD;
  return clampUnit(value);
}
function sanitizeDitherMode(value) {
  return value === "ordered" ? "ordered" : "none";
}
function byteAt2(data, index) {
  const value = data[index];
  if (typeof value !== "number" || !Number.isFinite(value))
    return 0;
  return Math.max(0, Math.min(255, Math.round(value)));
}
function clampUnit(value) {
  if (value <= 0)
    return 0;
  if (value >= 1)
    return 1;
  return value;
}
function clampRange(value, min, max) {
  if (value <= min)
    return min;
  if (value >= max)
    return max;
  return value;
}

// node_modules/@flyingrobots/bijou-tui/dist/raster-glyph.part04.js
function adjustSample(sample, x, y, adjustments) {
  if (sample === void 0)
    return void 0;
  return {
    ...sample,
    darkness: adjustedDarkness(sample.darkness, x, y, adjustments)
  };
}
function adjustedDarkness(darkness, x, y, adjustments) {
  let next = (darkness - 0.5) * adjustments.contrast + 0.5;
  if (adjustments.dither === "ordered") {
    next += orderedDitherOffset(x, y);
  }
  return clampUnit(next);
}
function orderedDitherOffset(x, y) {
  const row = BAYER_4X4[Math.abs(Math.floor(y)) % BAYER_4X4.length];
  const value = row?.[Math.abs(Math.floor(x)) % row.length] ?? 0;
  return (value - 7.5) / 16 * ORDERED_DITHER_STRENGTH;
}
function createFitTransform(frame, columns, rows, fit, cellAspectRatio, zoom, panX, panY) {
  if (fit === "stretch") {
    const drawWidth2 = columns * zoom;
    const drawHeight2 = rows * zoom;
    return {
      scaleX: drawWidth2 / frame.width,
      scaleY: drawHeight2 / frame.height,
      offsetX: clampDrawOffset((columns - drawWidth2) / 2 + panX, columns, drawWidth2),
      offsetY: clampDrawOffset((rows - drawHeight2) / 2 + panY, rows, drawHeight2),
      drawWidth: drawWidth2,
      drawHeight: drawHeight2
    };
  }
  const visualTargetWidth = columns * cellAspectRatio;
  const scaleX = visualTargetWidth / frame.width;
  const scaleY = rows / frame.height;
  const baseScale = fit === "contain" ? Math.min(scaleX, scaleY) : Math.max(scaleX, scaleY);
  const scale = baseScale * zoom;
  const drawWidth = frame.width * scale / cellAspectRatio;
  const drawHeight = frame.height * scale;
  return {
    scaleX: scale / cellAspectRatio,
    scaleY: scale,
    offsetX: clampDrawOffset((columns - drawWidth) / 2 + panX, columns, drawWidth),
    offsetY: clampDrawOffset((rows - drawHeight) / 2 + panY, rows, drawHeight),
    drawWidth,
    drawHeight
  };
}
function clampDrawOffset(offset, targetSize, drawSize) {
  if (drawSize <= targetSize)
    return (targetSize - drawSize) / 2;
  return clampRange(offset, targetSize - drawSize, 0);
}

// node_modules/@flyingrobots/bijou-tui/dist/raster-glyph.part06.js
function cellForAccumulatedColors(char, colorMode, colors, darkColors, lightColors) {
  if (colorMode === "none")
    return { char, empty: false };
  if (colorMode === "fg")
    return colorCell(char, averagedColor(colors), void 0);
  return colorCell(char, averagedColor(darkColors), averagedColor(lightColors));
}
function colorCell(char, fgRGB, bgRGB) {
  const cell = { char, empty: false };
  if (fgRGB !== void 0)
    cell.fgRGB = fgRGB;
  if (bgRGB !== void 0)
    cell.bgRGB = bgRGB;
  return cell;
}
function accumulateSampleColors(sample, colors, darkColors, lightColors, threshold) {
  if (sample?.color === void 0)
    return;
  accumulateColor(colors, sample.color[0], sample.color[1], sample.color[2]);
  if (sample.darkness >= threshold) {
    accumulateColor(darkColors, sample.color[0], sample.color[1], sample.color[2]);
  } else {
    accumulateColor(lightColors, sample.color[0], sample.color[1], sample.color[2]);
  }
}
function readPixel(frame, x, y) {
  const offset = (y * frame.width + x) * 4;
  const r = byteAt2(frame.data, offset);
  const g = byteAt2(frame.data, offset + 1);
  const b = byteAt2(frame.data, offset + 2);
  const alpha = byteAt2(frame.data, offset + 3) / 255;
  const luma = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
  const brightness = (1 - alpha) * 1 + alpha * luma;
  return {
    r,
    g,
    b,
    alpha,
    darkness: 1 - brightness
  };
}
function createColorAccumulator() {
  return { r: 0, g: 0, b: 0, count: 0 };
}
function accumulateColor(accumulator, r, g, b) {
  accumulator.r += r;
  accumulator.g += g;
  accumulator.b += b;
  accumulator.count++;
}
function averagedColor(accumulator) {
  if (accumulator.count === 0)
    return void 0;
  return [
    Math.round(accumulator.r / accumulator.count),
    Math.round(accumulator.g / accumulator.count),
    Math.round(accumulator.b / accumulator.count)
  ];
}
function validateRgbaFrame(frame) {
  const width = sanitizeDimension(frame.width);
  const height = sanitizeDimension(frame.height);
  if (width <= 0 || height <= 0) {
    throw new RangeError("RGBA frame width and height must be positive integers.");
  }
  const requiredLength = width * height * 4;
  if (frame.data.length < requiredLength) {
    throw new RangeError(`RGBA frame data must contain at least ${String(requiredLength)} values.`);
  }
}
function sanitizeDimension(value) {
  if (!Number.isFinite(value) || value <= 0)
    return 0;
  return Math.floor(value);
}

// node_modules/@flyingrobots/bijou-tui/dist/raster-glyph.part05.js
function sampleTargetRect(frame, transform2, tx0, ty0, tx1, ty1) {
  const rect = sourceRectForTargetRect(frame, transform2, tx0, ty0, tx1, ty1);
  if (rect === void 0)
    return void 0;
  const colors = createColorAccumulator();
  let totalDarkness = 0;
  let sampleCount = 0;
  const startX = Math.max(0, Math.floor(rect.x0));
  const endX = Math.min(frame.width, Math.ceil(rect.x1));
  const startY = Math.max(0, Math.floor(rect.y0));
  const endY = Math.min(frame.height, Math.ceil(rect.y1));
  for (let py = startY; py < endY; py++) {
    for (let px = startX; px < endX; px++) {
      const centerX = px + 0.5;
      const centerY = py + 0.5;
      if (centerX < rect.x0 || centerX > rect.x1 || centerY < rect.y0 || centerY > rect.y1) {
        continue;
      }
      const pixel = readPixel(frame, px, py);
      totalDarkness += pixel.darkness;
      if (pixel.alpha > 0) {
        accumulateColor(colors, pixel.r, pixel.g, pixel.b);
      }
      sampleCount++;
    }
  }
  if (sampleCount === 0) {
    const px = Math.max(0, Math.min(frame.width - 1, Math.floor((rect.x0 + rect.x1) / 2)));
    const py = Math.max(0, Math.min(frame.height - 1, Math.floor((rect.y0 + rect.y1) / 2)));
    const pixel = readPixel(frame, px, py);
    totalDarkness = pixel.darkness;
    if (pixel.alpha > 0) {
      accumulateColor(colors, pixel.r, pixel.g, pixel.b);
    }
    sampleCount = 1;
  }
  return {
    darkness: totalDarkness / sampleCount,
    color: averagedColor(colors)
  };
}
function sourceRectForTargetRect(frame, transform2, tx0, ty0, tx1, ty1) {
  const visibleX0 = Math.max(tx0, transform2.offsetX);
  const visibleY0 = Math.max(ty0, transform2.offsetY);
  const visibleX1 = Math.min(tx1, transform2.offsetX + transform2.drawWidth);
  const visibleY1 = Math.min(ty1, transform2.offsetY + transform2.drawHeight);
  if (visibleX0 >= visibleX1 || visibleY0 >= visibleY1) {
    return void 0;
  }
  const x0 = clampRange((visibleX0 - transform2.offsetX) / transform2.scaleX, 0, frame.width);
  const y0 = clampRange((visibleY0 - transform2.offsetY) / transform2.scaleY, 0, frame.height);
  const x1 = clampRange((visibleX1 - transform2.offsetX) / transform2.scaleX, 0, frame.width);
  const y1 = clampRange((visibleY1 - transform2.offsetY) / transform2.scaleY, 0, frame.height);
  if (x0 >= x1 || y0 >= y1)
    return void 0;
  return { x0, y0, x1, y1 };
}
function cellForSample(char, sample, colorMode, threshold) {
  if (sample === void 0)
    return { char: " ", empty: false };
  if (colorMode === "none")
    return { char, empty: false };
  if (colorMode === "fg")
    return colorCell(char, sample.color, void 0);
  return sample.darkness >= threshold ? colorCell(char, sample.color, void 0) : colorCell(char, void 0, sample.color);
}

// node_modules/@flyingrobots/bijou-tui/dist/raster-glyph.part03.js
function renderBraille(surface, frame, transform2, thresholdValue, colorMode, adjustments) {
  const threshold = sanitizeThreshold(thresholdValue);
  for (let y = 0; y < surface.height; y++) {
    for (let x = 0; x < surface.width; x++) {
      let code = 0;
      const colors = createColorAccumulator();
      const darkColors = createColorAccumulator();
      const lightColors = createColorAccumulator();
      for (let sy = 0; sy < 4; sy++) {
        for (let sx = 0; sx < 2; sx++) {
          const sample = sampleTargetRect(frame, transform2, x + sx / 2, y + sy / 4, x + (sx + 1) / 2, y + (sy + 1) / 4);
          const adjustedSample = adjustSample(sample, x * 2 + sx, y * 4 + sy, adjustments);
          accumulateSampleColors(adjustedSample, colors, darkColors, lightColors, threshold);
          if ((adjustedSample?.darkness ?? -1) >= threshold) {
            code |= BRAILLE_DOT_MAP[sy]?.[sx] ?? 0;
          }
        }
      }
      const char = String.fromCharCode(10240 + code);
      surface.set(x, y, cellForAccumulatedColors(char, colorMode, colors, darkColors, lightColors));
    }
  }
}
function renderQuad(surface, frame, transform2, thresholdValue, colorMode, adjustments) {
  const threshold = sanitizeThreshold(thresholdValue);
  for (let y = 0; y < surface.height; y++) {
    for (let x = 0; x < surface.width; x++) {
      let mask = 0;
      const colors = createColorAccumulator();
      const darkColors = createColorAccumulator();
      const lightColors = createColorAccumulator();
      for (let sy = 0; sy < 2; sy++) {
        for (let sx = 0; sx < 2; sx++) {
          const sample = sampleTargetRect(frame, transform2, x + sx / 2, y + sy / 2, x + (sx + 1) / 2, y + (sy + 1) / 2);
          const adjustedSample = adjustSample(sample, x * 2 + sx, y * 2 + sy, adjustments);
          accumulateSampleColors(adjustedSample, colors, darkColors, lightColors, threshold);
          if (adjustedSample !== void 0 && adjustedSample.darkness >= threshold) {
            mask |= 1 << sy * 2 + sx;
          }
        }
      }
      const char = QUAD_CHARS[mask] ?? " ";
      surface.set(x, y, cellForAccumulatedColors(char, colorMode, colors, darkColors, lightColors));
    }
  }
}
function glyphForDarkness(darkness, glyphs, order) {
  if (glyphs.length === 1)
    return glyphs[0] ?? " ";
  const t = order === "light-to-dark" ? darkness : 1 - darkness;
  const index = Math.round(clampUnit(t) * (glyphs.length - 1));
  return glyphs[index] ?? glyphs[glyphs.length - 1] ?? " ";
}

// node_modules/@flyingrobots/bijou-tui/dist/raster-glyph.part02.js
var QUAD_CHARS = [
  " ",
  "\u2598",
  "\u259D",
  "\u2580",
  "\u2596",
  "\u258C",
  "\u259E",
  "\u259B",
  "\u2597",
  "\u259A",
  "\u2590",
  "\u259C",
  "\u2584",
  "\u2599",
  "\u259F",
  "\u2588"
];
function validateRasterGlyphCharset(chars) {
  const glyphs = Array.from(chars);
  if (glyphs.length === 0) {
    throw new RangeError("Raster glyph charset must contain at least one glyph.");
  }
  for (const glyph of glyphs) {
    if (glyph === "\n" || glyph === "\r") {
      throw new RangeError("Raster glyph charset must be single-line.");
    }
    const codePoint = glyph.codePointAt(0);
    if (codePoint !== void 0 && (codePoint < 32 || codePoint === 127)) {
      throw new RangeError("Raster glyph charset cannot contain control characters.");
    }
  }
  return glyphs;
}
function rasterToGlyphSurface(frame, options) {
  validateRgbaFrame(frame);
  const columns = sanitizeDimension(options.columns);
  const rows = sanitizeDimension(options.rows);
  const surface = createSurface(columns, rows, { char: " ", empty: false });
  if (columns === 0 || rows === 0)
    return surface;
  const fit = options.fit ?? "stretch";
  const cellAspectRatio = sanitizeCellAspectRatio(options.cellAspectRatio);
  const zoom = sanitizeZoom(options.zoom);
  const panX = sanitizePan(options.panX);
  const panY = sanitizePan(options.panY);
  const colorMode = options.colorMode ?? "none";
  const renderer = options.renderer ?? DEFAULT_RENDERER;
  const adjustments = {
    contrast: sanitizeContrast(options.contrast),
    dither: sanitizeDitherMode(options.dither)
  };
  const transform2 = createFitTransform(frame, columns, rows, fit, cellAspectRatio, zoom, panX, panY);
  switch (renderer.kind) {
    case "charset":
      renderCharset(surface, frame, transform2, renderer, colorMode, adjustments);
      break;
    case "braille":
      renderBraille(surface, frame, transform2, renderer.threshold, colorMode, adjustments);
      break;
    case "quad":
      renderQuad(surface, frame, transform2, renderer.threshold, colorMode, adjustments);
      break;
  }
  return surface;
}
function renderCharset(surface, frame, transform2, renderer, colorMode, adjustments) {
  const glyphs = validateRasterGlyphCharset(renderer.chars ?? DEFAULT_RASTER_GLYPH_CHARSET);
  const order = renderer.order ?? "light-to-dark";
  for (let y = 0; y < surface.height; y++) {
    for (let x = 0; x < surface.width; x++) {
      const sample = sampleTargetRect(frame, transform2, x, y, x + 1, y + 1);
      const adjustedSample = adjustSample(sample, x, y, adjustments);
      const char = adjustedSample === void 0 ? " " : glyphForDarkness(adjustedSample.darkness, glyphs, order);
      surface.set(x, y, cellForSample(char, adjustedSample, colorMode, DEFAULT_THRESHOLD));
    }
  }
}

// src/domain/errors.ts
var JeditDomainError = class extends Error {
  constructor(message2) {
    super(message2);
    this.name = this.constructor.name;
  }
};
var DuplicateKeyBindingError = class extends JeditDomainError {
};
var MissingCapabilityError = class extends JeditDomainError {
};
var DuplicateThemeVariableError = class extends JeditDomainError {
};

// src/ui/feedback.ts
var NOTIFICATION_TICK_MS = 40;
var NOTIFICATION_VARIANT_TOAST = "TOAST";
var NOTIFICATION_TONE_ERROR = "ERROR";
var NOTIFICATION_TONE_INFO = "INFO";
var NOTIFICATION_TONE_WARNING = "WARNING";
var NOTIFICATION_PLACEMENT_BOTTOM_CENTER = "BOTTOM_CENTER";
var NOTIFICATION_PLACEMENT_LOWER_RIGHT = "LOWER_RIGHT";
var NotificationVariants = Object.freeze({
  Toast: NOTIFICATION_VARIANT_TOAST
});
var NotificationTones = Object.freeze({
  Error: NOTIFICATION_TONE_ERROR,
  Info: NOTIFICATION_TONE_INFO,
  Warning: NOTIFICATION_TONE_WARNING
});
var NotificationPlacements = Object.freeze({
  BottomCenter: NOTIFICATION_PLACEMENT_BOTTOM_CENTER,
  LowerRight: NOTIFICATION_PLACEMENT_LOWER_RIGHT
});
function createFeedbackState() {
  return {
    notifications: createNotificationState(),
    notificationLoopActive: false,
    footerVisible: true
  };
}
function isFooterToggleKey(msg) {
  return !msg.ctrl && !msg.alt && msg.key === "?" || !msg.ctrl && !msg.alt && msg.shift && msg.key === "/";
}
function createNotificationTickCmd(createMsg) {
  return async (_emit, caps) => {
    if (!caps.sleep) {
      throw new MissingCapabilityError("Notification ticking requires sleep capability.");
    }
    await caps.sleep(NOTIFICATION_TICK_MS);
    return createMsg(caps.now?.() ?? Date.now());
  };
}
function applyNotificationState(model, notifications, nowMs, createTickCmd, forceTick = false) {
  const trimmed = trimNotificationsToViewport(notifications, {
    screenWidth: model.columns,
    screenHeight: model.rows
  }, nowMs);
  const needsTick = notificationsNeedTick(trimmed);
  const next = {
    ...model,
    notifications: trimmed,
    notificationLoopActive: needsTick
  };
  if (needsTick && (forceTick || !model.notificationLoopActive)) {
    return [next, [createTickCmd()]];
  }
  return [next, []];
}
function pushNotificationToast(model, spec, nowMs, createTickCmd) {
  return applyNotificationState(
    model,
    pushNotification(model.notifications, spec, nowMs),
    nowMs,
    createTickCmd
  );
}
function pushErrorToast(model, title, message2, nowMs, createTickCmd) {
  return pushNotificationToast(model, {
    title,
    message: message2,
    variant: NotificationVariants.Toast,
    tone: NotificationTones.Error,
    placement: NotificationPlacements.BottomCenter
  }, nowMs, createTickCmd);
}
function pushRuntimeIssueToast(model, issue, createTickCmd) {
  return pushNotificationToast(model, {
    title: issue.level === "warning" ? "Runtime warning" : "Runtime error",
    message: `${issue.source}: ${issue.message}`,
    variant: NotificationVariants.Toast,
    tone: issue.level === "warning" ? NotificationTones.Warning : NotificationTones.Error,
    placement: NotificationPlacements.BottomCenter
  }, issue.atMs, createTickCmd);
}
function tickNotificationState(model, nowMs, createTickCmd) {
  return applyNotificationState(
    model,
    tickNotifications(model.notifications, nowMs),
    nowMs,
    createTickCmd,
    true
  );
}
function compositeFeedback(surface, notifications, columns, rows, helpOverlay) {
  const overlays = [
    ...renderNotificationStack(notifications, {
      screenWidth: columns,
      screenHeight: rows
    }),
    ...helpOverlay == null ? [] : [helpOverlay]
  ];
  if (overlays.length === 0) {
    return surface;
  }
  return compositeSurface(surface, overlays, helpOverlay == null ? void 0 : { dim: true });
}

// src/app/text-runtime-profile.ts
var TEXT_RUNTIME_PROFILE_ECHO_HOSTED = "echoHosted";

// src/domain/leader-key.ts
var PRINTABLE_KEY_LENGTH = 1;
var NON_PRINTING_KEY = /[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}]/u;
var DEFAULT_LEADER = "\\";
var STRING_TYPE = "string";
var CONSTRUCTION_TOKEN = /* @__PURE__ */ Symbol("jedit.leader-key.construction");
var InvalidLeaderKeyError = class extends JeditDomainError {
};
var LeaderKey = class _LeaderKey {
  #value;
  constructor(token, value) {
    if (token !== CONSTRUCTION_TOKEN || !isPrintableKey(value)) {
      throw new InvalidLeaderKeyError("LeaderKey must be created with LeaderKey.from");
    }
    this.#value = value;
    Object.freeze(this);
  }
  get value() {
    return this.#value;
  }
  static from(value) {
    return isPrintableKey(value) ? new _LeaderKey(CONSTRUCTION_TOKEN, value) : void 0;
  }
  static Default = new _LeaderKey(CONSTRUCTION_TOKEN, DEFAULT_LEADER);
};
Object.freeze(LeaderKey);
function isPrintableKey(value) {
  return typeof value === STRING_TYPE && Array.from(value).length === PRINTABLE_KEY_LENGTH && !NON_PRINTING_KEY.test(value);
}

// src/ui/source-line-number-mode.ts
var SOURCE_LINE_NUMBER_MODE = Object.freeze({
  Absolute: "absolute",
  Relative: "relative"
});
function nextSourceLineNumberMode(mode) {
  return mode === SOURCE_LINE_NUMBER_MODE.Absolute ? SOURCE_LINE_NUMBER_MODE.Relative : SOURCE_LINE_NUMBER_MODE.Absolute;
}

// src/app/workspace/command-line.ts
var CommandLineDispatchPostureKinds = Object.freeze({
  Invalid: "invalid"
});
var COMMAND_LINE_INITIAL_CURSOR_INDEX = 0;
var COMMAND_LINE_INITIAL_COMPLETION_INDEX = 0;
var COMMAND_LINE_BACKSPACE_DELETE_COUNT = 1;
var COMMAND_LINE_COMPLETION_MIN_COUNT = 1;
var COMMAND_LINE_TITLE_SCREEN_OPEN = true;
function initialWorkspaceCommandLineState() {
  return inactiveWorkspaceCommandLineState();
}
function openWorkspaceCommandLine(model) {
  return {
    ...model,
    commandLineFilePreview: void 0,
    commandLineFilePreviewRequest: void 0,
    commandLine: {
      ...inactiveWorkspaceCommandLineState(),
      active: true,
      anchorCursorIndex: COMMAND_LINE_INITIAL_CURSOR_INDEX
    }
  };
}
function closeWorkspaceCommandLine(model) {
  return {
    ...model,
    commandLineFilePreview: void 0,
    commandLineFilePreviewRequest: void 0,
    commandLine: inactiveWorkspaceCommandLineState()
  };
}
function appendWorkspaceCommandLineInput(model, text) {
  const before = model.commandLine.input.slice(
    0,
    model.commandLine.cursorIndex
  );
  const after = model.commandLine.input.slice(model.commandLine.cursorIndex);
  return updateWorkspaceCommandLineInput(
    model,
    `${before}${text}${after}`,
    model.commandLine.cursorIndex + text.length
  );
}
function backspaceWorkspaceCommandLineInput(model) {
  if (model.commandLine.cursorIndex === COMMAND_LINE_INITIAL_CURSOR_INDEX) {
    return model;
  }
  const nextCursorIndex = model.commandLine.cursorIndex - COMMAND_LINE_BACKSPACE_DELETE_COUNT;
  return updateWorkspaceCommandLineInput(
    model,
    `${model.commandLine.input.slice(0, nextCursorIndex)}${model.commandLine.input.slice(model.commandLine.cursorIndex)}`,
    nextCursorIndex
  );
}
function moveWorkspaceCommandLineCursor(model, delta) {
  return {
    ...model,
    commandLine: {
      ...model.commandLine,
      cursorIndex: Math.max(
        COMMAND_LINE_INITIAL_CURSOR_INDEX,
        Math.min(
          model.commandLine.input.length,
          model.commandLine.cursorIndex + delta
        )
      )
    }
  };
}
function moveWorkspaceCommandLineCompletion(model, delta, completionCount) {
  if (completionCount < COMMAND_LINE_COMPLETION_MIN_COUNT) {
    return model;
  }
  return {
    ...model,
    commandLine: {
      ...model.commandLine,
      selectedCompletionIndex: Math.max(
        COMMAND_LINE_INITIAL_COMPLETION_INDEX,
        Math.min(
          completionCount - COMMAND_LINE_COMPLETION_MIN_COUNT,
          model.commandLine.selectedCompletionIndex + delta
        )
      )
    }
  };
}
function replaceWorkspaceCommandLineInput(model, replacement) {
  const next = replacedWorkspaceCommandLineInput(
    model.commandLine.input,
    replacement
  );
  return updateWorkspaceCommandLineInput(
    model,
    next.input,
    next.cursorIndex
  );
}
function workspaceCommandLineReplacementChangesInput(model, replacement) {
  const current = model.commandLine.input;
  const next = replacedWorkspaceCommandLineInput(current, replacement);
  return next.input !== current || next.cursorIndex !== model.commandLine.cursorIndex;
}
function invalidateWorkspaceCommandLine(model) {
  return {
    ...model,
    commandLine: {
      ...model.commandLine,
      dispatchPosture: {
        kind: CommandLineDispatchPostureKinds.Invalid,
        input: model.commandLine.input
      }
    }
  };
}
function canOpenWorkspaceCommandLine(model) {
  return canOpenWorkspaceCommandLineSurface(model) && model.focusPane === FocusPanes.Editor && model.viewMode === ViewModes.Source && model.commandLine?.active !== true && !model.quitConfirmOpen && !model.settingsOpen && !model.startupFileModalOpen;
}
function canOpenWorkspaceCommandLineSurface(model) {
  return model.editor == null ? COMMAND_LINE_TITLE_SCREEN_OPEN : model.editor.mode === EditorModes.Normal;
}
function updateWorkspaceCommandLineInput(model, input, cursorIndex3) {
  return {
    ...model,
    commandLineFilePreview: void 0,
    commandLineFilePreviewRequest: void 0,
    commandLine: {
      active: true,
      input,
      cursorIndex: cursorIndex3,
      anchorCursorIndex: model.commandLine.anchorCursorIndex ?? COMMAND_LINE_INITIAL_CURSOR_INDEX,
      selectedCompletionIndex: COMMAND_LINE_INITIAL_COMPLETION_INDEX
    }
  };
}
function replacedWorkspaceCommandLineInput(input, replacement) {
  const start = Math.max(
    COMMAND_LINE_INITIAL_CURSOR_INDEX,
    Math.min(input.length, replacement.start)
  );
  const end = Math.max(start, Math.min(input.length, replacement.end));
  const nextInput = `${input.slice(0, start)}${replacement.text}${input.slice(end)}`;
  return {
    input: nextInput,
    cursorIndex: start + replacement.text.length
  };
}
function inactiveWorkspaceCommandLineState() {
  return {
    active: false,
    input: "",
    cursorIndex: COMMAND_LINE_INITIAL_CURSOR_INDEX,
    selectedCompletionIndex: COMMAND_LINE_INITIAL_COMPLETION_INDEX
  };
}

// src/app/workspace/footer-rows.ts
var TWO_ROWS = 2;
var ONE_ROW = 1;
var NO_ROWS = 0;
function footerLayoutRows(layout) {
  return layout === FOOTER_LAYOUT.Compact ? ONE_ROW : TWO_ROWS;
}
function footerRowsFor(state) {
  if (state.footerVisible) return footerLayoutRows(state.footerLayout);
  return fileSearchHasFocus(state) ? ONE_ROW : NO_ROWS;
}

// src/ui/drawer-layout.ts
var DrawerKinds = Object.freeze({
  Files: "files",
  Graft: "graft"
});
var FILE_DRAWER_MIN_WIDTH = 22;
var FILE_DRAWER_MAX_WIDTH = 34;
var FILE_DRAWER_WIDTH_RATIO = 0.26;
var MIN_VIEWER_WIDTH_WITH_DRAWERS = 24;
var NO_DRAWER_WIDTH = 0;
var WIDTH_UNIT = 1;
var DRAWER_INDEX_FILES = 0;
var DRAWER_INDEX_GRAFT = 1;
function resolveWorkspaceLayout(columns, fileDrawerProgress, graftDrawerProgress) {
  const widths = fitDrawerWidths([
    resolveDrawerWidth(DrawerKinds.Files, columns, fileDrawerProgress),
    resolveDrawerWidth(DrawerKinds.Graft, columns, graftDrawerProgress)
  ], Math.max(NO_DRAWER_WIDTH, columns - MIN_VIEWER_WIDTH_WITH_DRAWERS));
  const fileDrawer = drawerLayoutForWidth(DrawerKinds.Files, columns, widths[DRAWER_INDEX_FILES] ?? NO_DRAWER_WIDTH);
  const graftDrawer = drawerLayoutForWidth(
    DrawerKinds.Graft,
    columns,
    widths[DRAWER_INDEX_GRAFT] ?? NO_DRAWER_WIDTH
  );
  return {
    fileDrawer,
    graftDrawer,
    viewer: {
      width: Math.max(1, columns - fileDrawer.width - graftDrawer.width),
      x: fileDrawer.width
    }
  };
}
function resolveDrawerWidth(kind, columns, progress) {
  return Math.round(resolveDrawerMaxWidth(kind, columns) * clamp01(progress));
}
function drawerLayoutForWidth(kind, columns, width, rightOffset = 0) {
  return {
    width,
    x: isRightDrawer(kind) ? Math.max(0, columns - rightOffset - width) : 0
  };
}
function fitDrawerWidths(widths, maxTotal) {
  const total = widths.reduce((sum, width) => sum + width, NO_DRAWER_WIDTH);
  if (total <= maxTotal) {
    return widths;
  }
  if (maxTotal <= NO_DRAWER_WIDTH) {
    return widths.map(() => NO_DRAWER_WIDTH);
  }
  return distributeScaledWidths(widths, maxTotal / total, maxTotal);
}
function distributeScaledWidths(widths, scale, maxTotal) {
  const scaled = widths.map((width) => Math.floor(width * scale));
  const remaining = maxTotal - scaled.reduce((sum, width) => sum + width, NO_DRAWER_WIDTH);
  return scaled.map((width, index) => index < remaining && (widths[index] ?? NO_DRAWER_WIDTH) > NO_DRAWER_WIDTH ? width + WIDTH_UNIT : width);
}
function resolveDrawerMaxWidth(_kind, columns) {
  return resolveFileDrawerMaxWidth(columns);
}
function resolveFileDrawerMaxWidth(columns) {
  return Math.max(FILE_DRAWER_MIN_WIDTH, Math.min(FILE_DRAWER_MAX_WIDTH, Math.floor(columns * FILE_DRAWER_WIDTH_RATIO)));
}
function isRightDrawer(kind) {
  return kind === DrawerKinds.Graft;
}
function clamp01(value) {
  if (!Number.isFinite(value)) {
    return 0;
  }
  return Math.max(0, Math.min(1, value));
}

// src/ui/fit-line.ts
var LINE_PAD_CHAR = " ";
var EMPTY_LINE2 = "";
function fitLine(text, width) {
  if (width <= 0) {
    return EMPTY_LINE2;
  }
  const clipped = clipToWidth2(text, width);
  const visible = visibleLineLength(clipped);
  if (visible >= width) {
    return clipped;
  }
  return `${clipped}${LINE_PAD_CHAR.repeat(width - visible)}`;
}
function visibleLineLength(text) {
  return visibleLength(text);
}
var WORD_SEPARATOR = " ";
var GRAPHEMES = new Intl.Segmenter(void 0, { granularity: "grapheme" });
function wrapLine(text, width) {
  if (width <= 0) return [EMPTY_LINE2];
  const state = { rows: [], row: EMPTY_LINE2 };
  for (const word of text.split(WORD_SEPARATOR)) appendWord(state, word, width);
  return [...state.rows, state.row];
}
function appendWord(state, word, width) {
  const candidate = state.row.length === 0 ? word : `${state.row}${WORD_SEPARATOR}${word}`;
  if (visibleLineLength(candidate) <= width) {
    state.row = candidate;
    return;
  }
  if (state.row.length > 0) state.rows.push(state.row);
  state.row = EMPTY_LINE2;
  for (const { segment } of GRAPHEMES.segment(word)) appendGrapheme(state, segment, width);
}
function appendGrapheme(state, grapheme, width) {
  if (state.row.length > 0 && visibleLineLength(`${state.row}${grapheme}`) > width) {
    state.rows.push(state.row);
    state.row = EMPTY_LINE2;
  }
  state.row = `${state.row}${grapheme}`;
}

// src/ui/source-window.ts
var ZERO_INDEX = 0;
var MIN_VISIBLE_COUNT = 1;
function createSourceWindowReadingFromLines(input) {
  const sourceLines = input.lines.length === ZERO_INDEX ? [""] : input.lines;
  const lineCount = Math.max(MIN_VISIBLE_COUNT, input.lineCount);
  const startLine = clampStartLine(input.startLine, sourceLines.length);
  const lines = sourceLines.slice(startLine, startLine + lineCount).map((line, index) => ({
    lineNumber: startLine + index,
    text: line
  }));
  return {
    startLine,
    lineCount: lines.length,
    totalLineCount: sourceLines.length,
    hasMoreBefore: startLine > ZERO_INDEX,
    hasMoreAfter: startLine + lines.length < sourceLines.length,
    lines
  };
}
function clampStartLine(startLine, totalLineCount) {
  if (startLine < ZERO_INDEX) {
    return ZERO_INDEX;
  }
  return Math.min(startLine, Math.max(ZERO_INDEX, totalLineCount - MIN_VISIBLE_COUNT));
}

// src/ui/source-highlight.ts
var ZERO_INDEX2 = 0;
var MIN_RENDER_SIZE = 1;
var SPACE_CHAR = " ";
function paintHighlightedSourceWindow(surface, reading, highlight, options) {
  const safeScrollCol = Math.max(ZERO_INDEX2, options.scrollCol);
  const safeWidth = Math.max(MIN_RENDER_SIZE, options.width);
  const safeHeight = Math.max(MIN_RENDER_SIZE, options.height);
  for (let row = ZERO_INDEX2; row < safeHeight; row += 1) {
    const sourceLine = reading.lines[row];
    const sourceText = sourceLine?.text ?? "";
    const sourceRow = sourceLine?.lineNumber ?? reading.startLine + row;
    for (let col = ZERO_INDEX2; col < safeWidth; col += 1) {
      const sourceCol = safeScrollCol + col;
      const char = sourceText[sourceCol] ?? SPACE_CHAR;
      const style = sourceHighlightStyleAt(
        highlight?.spans ?? [],
        sourceRow,
        sourceCol,
        options.theme
      );
      surface.set(options.x + col, options.y + row, {
        char,
        ...style,
        empty: false
      });
    }
  }
}
function sourceHighlightStyleAt(spans, row, column, theme) {
  const baseStyle = tokenStyle(theme.surface.workspace);
  for (const span of spans) {
    if (spanContainsCell(span, row, column)) {
      return mergeCellStyles(baseStyle, styleForRole(span.role, theme));
    }
  }
  return baseStyle;
}
function spanContainsCell(span, row, column) {
  if (row < span.range.start.row || row > span.range.end.row) {
    return false;
  }
  if (row === span.range.start.row && column < span.range.start.column) {
    return false;
  }
  if (row === span.range.end.row && column >= span.range.end.column) {
    return false;
  }
  return true;
}
function styleForRole(role, theme) {
  const sourceToken = theme.sourceRoleMap.get(role);
  if (sourceToken == null) {
    return {};
  }
  const token = theme.source.get(sourceToken);
  return token == null ? {} : tokenStyle(token);
}
function tokenStyle(token) {
  return {
    fg: token.fg,
    bg: token.bg,
    fgRGB: token.fgRGB,
    bgRGB: token.bgRGB,
    modifiers: token.modifiers == null ? void 0 : [...token.modifiers]
  };
}
function mergeCellStyles(base, overlay) {
  return {
    fg: overlay.fg ?? base.fg,
    bg: overlay.bg ?? base.bg,
    fgRGB: overlay.fgRGB ?? base.fgRGB,
    bgRGB: overlay.bgRGB ?? base.bgRGB,
    modifiers: overlay.modifiers ?? base.modifiers
  };
}

// src/ui/source-viewer.ts
var NORMAL_MODE = "normal";
var INSERT_MODE = "insert";
var FIRST_SOURCE_LINE_INDEX = 0;
var EMPTY_SOURCE_LINE_COUNT = 0;
var FIRST_VISIBLE_LINE_NUMBER = 1;
var GUTTER_DELETION_MARKER_WIDTH = 1;
var GUTTER_LINE_MARKER_WIDTH = 1;
var GUTTER_RULE_WIDTH = 1;
var GUTTER_RULE_GAP = 1;
var GUTTER_RULE = "\u2502";
var GUTTER_LINE_MARKER_CHAR = Object.freeze({
  inserted: "+",
  modified: "~",
  pending: "?",
  obstructed: "!"
});
var MIN_TEXT_VIEWPORT_WIDTH = 1;
var DEFAULT_LINE_NUMBER_MODE = SOURCE_LINE_NUMBER_MODE.Absolute;
var CURRENT_LINE_RELATIVE_NUMBER = 0;
function renderSourceViewer(surface, editor, highlight, options) {
  const sourceWindow = options.reading ?? createSourceWindowReadingFromLines({
    lines: editor.lines,
    startLine: editor.scrollRow,
    lineCount: options.viewport.height
  });
  const lineNumberMode = options.lineNumberMode ?? DEFAULT_LINE_NUMBER_MODE;
  const gutter = sourceViewerGutter(
    sourceWindow.totalLineCount,
    editor.cursorRow,
    lineNumberMode
  );
  paintSourceViewerGutter(surface, {
    reading: sourceWindow,
    options,
    gutter,
    cursorRow: editor.cursorRow,
    mode: lineNumberMode
  });
  const viewport2 = sourceTextViewport(options, gutter, editor.scrollCol);
  paintHighlightedSourceWindow(surface, sourceWindow, highlight, viewport2);
  paintCurrentSourceLineSurface(
    surface,
    editor,
    options,
    sourceWindow.startLine
  );
  paintSourceViewerCursor(surface, editor, options, viewport2, sourceWindow.startLine);
  return surface;
}
function paintCurrentSourceLineSurface(surface, editor, options, windowStartLine) {
  if (editor.mode !== NORMAL_MODE) {
    return;
  }
  const y = options.topPad + editor.cursorRow - windowStartLine;
  if (y < options.topPad || y >= options.topPad + options.viewport.height) {
    return;
  }
  const token = options.theme.surface.currentLine;
  const endX = Math.min(surface.width, options.leftPad + options.viewport.width);
  for (let x = Math.max(0, options.leftPad); x < endX; x += 1) {
    const cell = surface.get(x, y);
    surface.set(x, y, {
      ...cell,
      bg: token.bg,
      bgRGB: token.bgRGB,
      empty: false
    });
  }
}
function paintSourceViewerCursor(surface, editor, options, viewport2, windowStartLine) {
  const cursor = cursorDisplayPosition(editor);
  const cursorY = options.topPad + (cursor.row - windowStartLine);
  const cursorX = viewport2.x + (cursor.col - editor.scrollCol);
  if (cursorY >= options.topPad && cursorY < options.topPad + options.viewport.height && cursorX >= viewport2.x && cursorX < viewport2.x + viewport2.width) {
    const cell = surface.get(cursorX, cursorY);
    const token = editor.mode === NORMAL_MODE ? options.theme.cursor.normal : options.theme.cursor.insert;
    surface.set(cursorX, cursorY, {
      ...cell,
      char: cell.char.length > 0 ? cell.char : cursorFallbackChar(editor.mode),
      ...cellStyle(token),
      empty: false
    });
  }
}
function sourceViewerGutterWidth(totalLineCount, cursorRow = CURRENT_LINE_RELATIVE_NUMBER, mode = DEFAULT_LINE_NUMBER_MODE) {
  return sourceViewerGutter(totalLineCount, cursorRow, mode).width;
}
function sourceViewerGutter(totalLineCount, cursorRow, mode) {
  const numberWidth = lineNumberLabelWidth(totalLineCount, cursorRow, mode);
  return {
    numberWidth,
    width: numberWidth + GUTTER_DELETION_MARKER_WIDTH + GUTTER_LINE_MARKER_WIDTH + GUTTER_RULE_WIDTH + GUTTER_RULE_GAP
  };
}
function sourceTextViewport(options, gutter, scrollCol) {
  return {
    x: options.leftPad + gutter.width,
    y: options.topPad,
    scrollCol,
    width: Math.max(MIN_TEXT_VIEWPORT_WIDTH, options.viewport.width - gutter.width),
    height: options.viewport.height,
    theme: options.theme
  };
}
function paintSourceViewerGutter(surface, context) {
  const { reading, options, gutter, cursorRow, mode } = context;
  const tokens = options.gutterDimmed ? options.theme.gutter.dimmed : options.theme.gutter.normal;
  const deletionX = options.leftPad + gutter.numberWidth;
  const markerX = deletionX + GUTTER_DELETION_MARKER_WIDTH;
  const ruleX = markerX + GUTTER_LINE_MARKER_WIDTH;
  const markers = new Map(options.lineMarkers?.map((marker) => [marker.lineNumber, marker]));
  const deletions = deletionMarkersByLine(options.deletionMarkers, reading.totalLineCount);
  for (let row = 0; row < options.viewport.height; row += 1) {
    const sourceLine = reading.lines[row];
    const y = options.topPad + row;
    const label = sourceLine == null ? "" : sourceLineNumberLabel(sourceLine.lineNumber, mode, cursorRow).padStart(
      gutter.numberWidth,
      " "
    );
    const numberToken = sourceLine?.lineNumber === cursorRow ? tokens.currentLineNumber : tokens.lineNumber;
    paintGutterText(surface, label, options.leftPad, y, numberToken);
    paintGutterDeletion(
      surface,
      deletionX,
      y,
      deletionMarkerForRow(sourceLine?.lineNumber, row, reading.totalLineCount, deletions),
      tokens
    );
    paintGutterMarker(surface, markerX, y, sourceLine == null ? void 0 : markers.get(sourceLine.lineNumber), tokens);
    paintGutterCell(surface, ruleX, y, GUTTER_RULE, tokens.rule);
    paintGutterRuleGap(surface, ruleX, y, tokens.background);
  }
}
function deletionMarkersByLine(markers, totalLineCount) {
  return new Map(markers?.map((marker) => [
    deletionMarkerLineNumber(marker.boundaryLineNumber, totalLineCount),
    marker
  ]));
}
function deletionMarkerLineNumber(boundaryLineNumber, totalLineCount) {
  const lastLineNumber = Math.max(0, totalLineCount - 1);
  return Math.min(Math.max(0, boundaryLineNumber), lastLineNumber);
}
function deletionMarkerForRow(sourceLineNumber, row, totalLineCount, deletions) {
  if (sourceLineNumber != null) {
    return deletions.get(sourceLineNumber);
  }
  return totalLineCount === EMPTY_SOURCE_LINE_COUNT && row === FIRST_SOURCE_LINE_INDEX ? deletions.get(FIRST_SOURCE_LINE_INDEX) : void 0;
}
function paintGutterDeletion(surface, x, y, marker, tokens) {
  const token = marker == null ? tokens.background : tokens.deleted;
  paintGutterCell(surface, x, y, marker == null ? " " : "-", token);
}
function paintGutterMarker(surface, x, y, marker, tokens) {
  if (marker == null) {
    paintGutterCell(surface, x, y, " ", tokens.background);
    return;
  }
  paintGutterCell(
    surface,
    x,
    y,
    GUTTER_LINE_MARKER_CHAR[marker.kind],
    tokens[marker.kind]
  );
}
function sourceLineNumberLabel(lineNumber, mode, cursorRow) {
  if (mode === SOURCE_LINE_NUMBER_MODE.Absolute) {
    return String(lineNumber + FIRST_VISIBLE_LINE_NUMBER);
  }
  if (lineNumber === cursorRow) {
    return String(lineNumber + FIRST_VISIBLE_LINE_NUMBER);
  }
  return String(Math.abs(lineNumber - cursorRow));
}
function lineNumberLabelWidth(totalLineCount, cursorRow, mode) {
  const absoluteWidth = String(Math.max(FIRST_VISIBLE_LINE_NUMBER, totalLineCount)).length;
  if (mode === SOURCE_LINE_NUMBER_MODE.Absolute) {
    return absoluteWidth;
  }
  const maxRelative = Math.max(
    Math.abs(cursorRow),
    Math.abs(totalLineCount - FIRST_VISIBLE_LINE_NUMBER - cursorRow)
  );
  return Math.max(absoluteWidth, String(maxRelative).length);
}
function paintGutterRuleGap(surface, ruleX, y, token) {
  for (let gap = 0; gap < GUTTER_RULE_GAP; gap += 1) {
    paintGutterCell(surface, ruleX + gap + 1, y, " ", token);
  }
}
function paintGutterText(surface, text, x, y, token) {
  for (let index = 0; index < text.length; index += 1) {
    paintGutterCell(surface, x + index, y, text[index] ?? " ", token);
  }
}
function paintGutterCell(surface, x, y, char, token) {
  if (x < 0 || y < 0 || x >= surface.width || y >= surface.height) {
    return;
  }
  const cell = surface.get(x, y);
  surface.set(x, y, {
    ...cell,
    char,
    ...cellStyle(token),
    empty: false
  });
}
function cursorDisplayPosition(editor) {
  if (editor.mode === INSERT_MODE) {
    return {
      row: editor.cursorRow,
      col: editor.cursorCol
    };
  }
  const line = editor.lines[editor.cursorRow] ?? "";
  return {
    row: editor.cursorRow,
    col: line.length === 0 ? 0 : Math.min(editor.cursorCol, line.length - 1)
  };
}
function cursorFallbackChar(mode) {
  return mode === NORMAL_MODE ? " " : "\u2502";
}
function cellStyle(token) {
  return {
    fg: token.fg,
    bg: token.bg,
    fgRGB: token.fgRGB,
    bgRGB: token.bgRGB,
    modifiers: token.modifiers == null ? void 0 : [...token.modifiers]
  };
}

// src/app/workspace/viewport.ts
var MIN_COLUMNS = 60;
var MIN_ROWS = 12;
var VIEWER_LEFT_PAD = 4;
var VIEWER_TOP_PAD = 1;
var DRAWER_INNER_PAD = 1;
var FILE_SEARCH_ROW = DRAWER_INNER_PAD;
var FILE_SEARCH_SEPARATOR_ROW = FILE_SEARCH_ROW + 1;
var FILE_SEARCH_LIST_TOP = FILE_SEARCH_ROW + 1;
function fileSearchListHeight(height) {
  return Math.max(0, height - FILE_SEARCH_LIST_TOP - DRAWER_INNER_PAD);
}
var WORKSPACE_BODY_TOP_OFFSET = 2;
var HEADER_ROWS = 2;
function clamp012(value) {
  if (!Number.isFinite(value)) {
    return 0;
  }
  return Math.max(0, Math.min(1, value));
}
function clampIndex(index, size) {
  if (size <= 0) {
    return 0;
  }
  return Math.max(0, Math.min(size - 1, index));
}
function listScrollOffset(selectedIndex, total, height) {
  const visibleRows = Math.max(1, height);
  if (total <= visibleRows) {
    return 0;
  }
  const centred = selectedIndex - Math.floor(visibleRows / 2);
  return Math.max(0, Math.min(total - visibleRows, centred));
}
function workspaceFooterRows(options) {
  return footerRowsFor(options);
}
function workspaceBodyHeight(options) {
  const footerRows = workspaceFooterRows(options);
  return Math.max(1, options.rows - HEADER_ROWS - footerRows);
}
function viewerViewport(width, height) {
  return {
    width: Math.max(1, width - VIEWER_LEFT_PAD * 2),
    height: Math.max(1, height - VIEWER_TOP_PAD * 2)
  };
}
function editorViewport(model) {
  const bodyHeight = workspaceBodyHeight(model);
  const layout = resolveWorkspaceLayout(
    model.columns,
    model.fileDrawerProgress,
    model.graftDrawerProgress
  );
  const viewport2 = viewerViewport(layout.viewer.width, bodyHeight);
  return {
    ...viewport2,
    width: editorTextViewportWidth(model, viewport2.width)
  };
}
function editorTextViewportWidth(model, viewerWidth) {
  if (model.editor == null || model.lineNumberMode == null) {
    return viewerWidth;
  }
  const gutterWidth = sourceViewerGutterWidth(
    model.editor.lines.length,
    model.editor.cursorRow,
    model.lineNumberMode
  );
  return Math.max(1, viewerWidth - gutterWidth);
}

// src/app/workspace/directory-change-failure.ts
function directoryChangeFailure(model, path, action, cause, context) {
  const issue = context.fileSystem.describeDirectoryIssue(action, path, cause);
  return pushErrorToast(
    model,
    issue.title,
    issue.message,
    context.nowMs(),
    () => createNotificationTickCmd((atMs) => ({ type: WorkspaceMessageTypes.NotificationTick, atMs }))
  );
}

// src/app/workspace/workspace-key.ts
var WorkspaceKeys = Object.freeze({
  Backtick: "`",
  One: "1",
  Two: "2",
  Colon: ":",
  Period: ".",
  W: "w",
  A: "a",
  C: "c",
  D: "d",
  Q: "q",
  S: "s",
  B: "b",
  G: "g",
  H: "h",
  J: "j",
  K: "k",
  L: "l",
  M: "m",
  UpperM: "M",
  O: "o",
  R: "r",
  Escape: "escape",
  Tab: "tab",
  Space: "space",
  Backspace: "backspace",
  ArrowLeft: "left",
  ArrowRight: "right",
  ArrowUp: "up",
  ArrowDown: "down",
  PageUp: "pageup",
  PageDown: "pagedown",
  Enter: "enter",
  Return: "return",
  Shift: "shift"
});
function isWorkspaceRefreshKey(msg) {
  return msg.key === WorkspaceKeys.R;
}
function isWorkspaceBackKey(msg) {
  return msg.key === WorkspaceKeys.Backspace;
}
function isWorkspaceDownKey(msg) {
  return msg.key === WorkspaceKeys.ArrowDown || msg.key === WorkspaceKeys.J;
}
function isWorkspaceUpKey(msg) {
  return msg.key === WorkspaceKeys.ArrowUp || msg.key === WorkspaceKeys.K;
}
function isWorkspaceOpenKey(msg) {
  return msg.key === WorkspaceKeys.Enter || msg.key === WorkspaceKeys.ArrowRight || msg.key === WorkspaceKeys.L;
}

// src/app/workspace/file-tree-expansion.ts
var ROOT_DEPTH = 0;
var CHILD_DEPTH = 1;
var FIRST_CHILD_OFFSET = 1;
var COLLAPSE_KEYS = /* @__PURE__ */ new Set([WorkspaceKeys.ArrowLeft, WorkspaceKeys.H]);
var TOGGLE_KEYS = /* @__PURE__ */ new Set([WorkspaceKeys.Enter]);
var EXPAND_KEYS = /* @__PURE__ */ new Set([WorkspaceKeys.ArrowRight, WorkspaceKeys.L]);
function cwdEntries(model) {
  const tree = model.fileTree;
  return tree == null ? model.entries : model.entries.filter((entry) => tree[entry.path]?.parentPath == null);
}
function toggleFileTreeDirectory(model, context) {
  const entry = selectedFileSearchEntry(model);
  if (entry?.kind !== FileEntryKinds.Directory) return [model, []];
  if (model.fileTree?.[entry.path]?.expanded) return [collapseDirectory(model), []];
  try {
    return [expandDirectory(model, context), []];
  } catch (cause) {
    return directoryChangeFailure(model, entry.path, DIRECTORY_ACTION_OPEN, cause instanceof Error ? cause : String(cause), context);
  }
}
function updateInlineDirectoryKey(msg, model, context) {
  const entry = selectedFileSearchEntry(model);
  if (COLLAPSE_KEYS.has(msg.key)) return collapseOrParent(model);
  if (entry?.kind !== FileEntryKinds.Directory) return void 0;
  if (TOGGLE_KEYS.has(msg.key)) return toggleFileTreeDirectory(model, context);
  if (!EXPAND_KEYS.has(msg.key)) return void 0;
  return expandOrEnterChild(model, context);
}
function expandOrEnterChild(model, context) {
  const entry = model.entries[model.selectedIndex];
  if (entry == null) return [model, []];
  if (!model.fileTree?.[entry.path]?.expanded) return toggleFileTreeDirectory(model, context);
  const child = fileSearchEntries(model).find((row) => row.index > model.selectedIndex);
  const parentPath = child == null ? void 0 : model.fileTree?.[child.entry.path]?.parentPath;
  return [parentPath === entry.path && child != null ? { ...model, selectedIndex: child.index } : model, []];
}
function collapseOrParent(model) {
  const entry = selectedFileSearchEntry(model);
  const node = entry == null ? void 0 : model.fileTree?.[entry.path];
  if (node?.expanded) return [collapseDirectory(model), []];
  const parent = model.entries.findIndex((candidate) => candidate.path === node?.parentPath);
  return [parent < 0 ? model : { ...model, selectedIndex: parent, fileHoveredIndex: void 0 }, []];
}
function expandDirectory(model, context) {
  const entry = model.entries[model.selectedIndex];
  if (entry == null) return model;
  const node = model.fileTree?.[entry.path] ?? { depth: ROOT_DEPTH, expanded: false };
  const paths = new Set(model.entries.map((row) => row.path));
  const children = context.fileSystem.loadEntries(entry.path).filter((row) => row.kind !== FileEntryKinds.Parent && !paths.has(row.path));
  const fileTree = { ...model.fileTree, [entry.path]: { ...node, expanded: true } };
  for (const child of children) fileTree[child.path] = { depth: node.depth + CHILD_DEPTH, parentPath: entry.path, expanded: false };
  const entries = [
    ...model.entries.slice(0, model.selectedIndex + FIRST_CHILD_OFFSET),
    ...children,
    ...model.entries.slice(model.selectedIndex + FIRST_CHILD_OFFSET)
  ];
  return { ...model, entries, fileTree, fileHoveredIndex: void 0 };
}
function collapseDirectory(model) {
  const entry = model.entries[model.selectedIndex];
  if (entry == null) return model;
  const node = model.fileTree?.[entry.path];
  if (node == null) return model;
  const end = descendantEnd(model, node.depth);
  const removed = new Set(model.entries.slice(model.selectedIndex + FIRST_CHILD_OFFSET, end).map((row) => row.path));
  const fileTree = Object.fromEntries(Object.entries(model.fileTree ?? {}).filter(([path]) => !removed.has(path)));
  fileTree[entry.path] = { ...node, expanded: false };
  const next = {
    ...model,
    fileTree,
    entries: [...model.entries.slice(0, model.selectedIndex + FIRST_CHILD_OFFSET), ...model.entries.slice(end)],
    fileHoveredIndex: void 0
  };
  const visible = fileSearchEntries(next);
  if (visible.some((row) => row.index === model.selectedIndex)) return { ...next, selectedIndex: model.selectedIndex };
  return { ...fileSearchWithInput(next, EMPTY_FILE_SEARCH), selectedIndex: model.selectedIndex };
}
function descendantEnd(model, depth) {
  let end = model.selectedIndex + FIRST_CHILD_OFFSET;
  while (end < model.entries.length && rowDepth(model, end) > depth) end += FIRST_CHILD_OFFSET;
  return end;
}
function rowDepth(model, index) {
  const path = model.entries[index]?.path;
  return path == null ? ROOT_DEPTH : model.fileTree?.[path]?.depth ?? ROOT_DEPTH;
}

// src/app/workspace/startup-file-modal.ts
var STARTUP_INTRO_COMPLETE_SECONDS = 7;
var STARTUP_FILE_MODAL_MIN_SELECTION = 0;
function initialStartupFileModalState() {
  return {
    // The title is a static logo: there is no intro to play, so startup begins
    // complete and idle ticks do not keep the workspace rendering.
    startupIntroComplete: true,
    startupFileModalOpen: false,
    startupFileDrawerProgress: 0,
    startupFileModalInput: "",
    startupFileModalSelectedIndex: STARTUP_FILE_MODAL_MIN_SELECTION
  };
}
function applyStartupIntroTime(model) {
  return shouldCompleteStartupIntro(model) ? completeStartupIntro(model) : model;
}
function isStartupIntroSkipCandidate(model) {
  return model.editor == null && model.focusPane === FocusPanes.Editor && model.commandLine?.active !== true && !model.settingsOpen && !model.startupIntroComplete && !model.startupFileModalOpen;
}
function isStartupFileModalReopenCandidate(model) {
  return model.editor == null && model.focusPane === FocusPanes.Editor && model.commandLine?.active !== true && !model.settingsOpen && !model.quitConfirmOpen && model.startupIntroComplete && !model.startupFileModalOpen;
}
function completeStartupIntro(model) {
  return {
    ...model,
    startupIntroComplete: true,
    startupFileModalOpen: false
  };
}
function closeStartupFileModal(model) {
  return {
    ...model,
    startupFileModalOpen: false,
    startupFileDrawerProgress: 0
  };
}
function dismissStartupFileModal(model) {
  return {
    ...model,
    startupFileModalOpen: false
  };
}
function startupFileModalRows(entries) {
  return entries.filter((entry) => entry.kind !== FileEntryKinds.Parent).map((entry) => ({ entry }));
}
function startupFileModalSelectedRow(model) {
  const rows = startupFileModalRows(cwdEntries(model));
  return rows[clampIndex(model.startupFileModalSelectedIndex, rows.length)];
}
function moveStartupFileModalSelection(model, delta) {
  const rows = startupFileModalRows(cwdEntries(model));
  return {
    ...model,
    startupFileModalSelectedIndex: clampIndex(
      model.startupFileModalSelectedIndex + delta,
      rows.length
    )
  };
}
function shouldCompleteStartupIntro(model) {
  return isStartupIntroSkipCandidate(model) && model.time >= STARTUP_INTRO_COMPLETE_SECONDS;
}

// src/app/workspace/workspace-causal-gutter-basis.ts
var BASIS_LAST_SAVE = "last-save";
var BASIS_IMPORT = "import";
var WorkspaceCausalGutterBasisKinds = Object.freeze({
  LastSave: BASIS_LAST_SAVE,
  Import: BASIS_IMPORT
});
var BASIS_ORDER = Object.freeze([
  BASIS_LAST_SAVE,
  BASIS_IMPORT
]);
var INITIAL_WORKSPACE_CAUSAL_GUTTER_BASIS = Object.freeze({
  kind: BASIS_LAST_SAVE
});
function nextWorkspaceCausalGutterBasis(current, delta) {
  const currentIndex = BASIS_ORDER.indexOf(current?.kind ?? BASIS_LAST_SAVE);
  const nextIndex = positiveModulo((currentIndex < 0 ? 0 : currentIndex) + delta, BASIS_ORDER.length);
  const nextKind = BASIS_ORDER[nextIndex] ?? BASIS_LAST_SAVE;
  return { kind: nextKind };
}
function workspaceCausalGutterBasisHeadId(basis, durability) {
  if (basis == null || basis.kind === BASIS_LAST_SAVE) {
    return workspaceBufferFileBasisHeadId(durability.file);
  }
  if (basis.kind === BASIS_IMPORT) {
    return nonEmptyId3(durability.importBasisHeadId);
  }
  return void 0;
}
function workspaceCurrentCausalHeadId(durability) {
  return durability.causal.kind === WorkspaceBufferCausalDurabilityKinds.Admitted ? nonEmptyId3(durability.causal.headId) : void 0;
}
function positiveModulo(value, size) {
  return (value % size + size) % size;
}
function nonEmptyId3(value) {
  return value == null || value.trim().length === 0 ? void 0 : value;
}

// src/app/workspace/initial-workspace-state.ts
var INITIAL_WORKSPACE_LINE_NUMBER_MODE = SOURCE_LINE_NUMBER_MODE.Absolute;

// src/app/workspace/init.ts
var INITIAL_FOCUS_PANE = FocusPanes.Editor;
var INITIAL_VIEW_MODE = ViewModes.Source;
var INITIAL_LINE_NUMBER_MODE = INITIAL_WORKSPACE_LINE_NUMBER_MODE;
function createInitialModel(cwd, columns, rows, snapshot) {
  const { jeditTheme, i18n, entries, nowMs } = snapshot;
  const textRuntimeProfile = TEXT_RUNTIME_PROFILE_ECHO_HOSTED;
  return {
    i18n,
    workspaceRoot: cwd,
    workspaceSearchRoot: snapshot.searchRoot,
    cwd,
    entries,
    selectedIndex: 0,
    fileSearch: EMPTY_FILE_SEARCH,
    fileSearchEditing: false,
    fileExplorerPreviewRequestId: 0,
    editor: void 0,
    ...initialBufferRegistryState(),
    textRuntimeProfile,
    textAuthority: createWorkspaceTextAuthority(textRuntimeProfile),
    textRequestId: 0,
    viewMode: INITIAL_VIEW_MODE,
    focusPane: INITIAL_FOCUS_PANE,
    ...initialDrawerState(),
    ...initialStartupFileModalState(),
    commandLine: initialWorkspaceCommandLineState(),
    ...createFeedbackState(),
    ...initialShellState(),
    ...initialPresentationState(snapshot),
    ...initialSettingsState(),
    jeditTheme,
    ...initialGraftState(),
    ...initialSourceHighlightState(),
    ...initialCommandLineFilePreviewState(),
    columns,
    rows,
    ...initialRuntimeState(nowMs)
  };
}
function initialBufferRegistryState() {
  return {
    buffers: emptyWorkspaceBufferRegistry(),
    activeBufferId: void 0
  };
}
function initialDrawerState() {
  return {
    fileDrawerOpen: false,
    fileDrawerProgress: 0,
    graftDrawerOpen: false,
    graftDrawerProgress: 0
  };
}
function initialSettingsState() {
  return {
    leaderKey: LeaderKey.Default,
    leaderCaptureActive: false,
    lineNumberMode: INITIAL_LINE_NUMBER_MODE,
    gutterDimmed: false,
    causalGutterBasis: INITIAL_WORKSPACE_CAUSAL_GUTTER_BASIS,
    settingsOpen: false,
    settingsFocusIndex: 0,
    settingsDiagnosticsOpen: false
  };
}
function initialShellState() {
  return {
    quitConfirmOpen: false,
    quitAfterSaveRequestId: void 0
  };
}
function initialGraftState() {
  return {
    graftDiagnostics: void 0,
    graftDiagnosticsLoading: false,
    graftDiagnosticsRequestId: 0,
    graftInfo: void 0,
    graftLoading: false,
    graftRequestId: 0,
    graftSelectedIndex: 0
  };
}
function initialSourceHighlightState() {
  return {
    sourceHighlight: void 0,
    sourceHighlightLoading: false,
    sourceHighlightRequestId: 0
  };
}
function initialCommandLineFilePreviewState() {
  return {
    commandLineFilePreview: void 0,
    commandLineFilePreviewRequestId: 0,
    commandLineFilePreviewRequest: void 0
  };
}
function initialRuntimeState(nowMs) {
  return {
    time: 0,
    perfVisible: false,
    lastFrameMs: nowMs,
    frameTimeMs: 0,
    frameTimeHistory: [],
    profiler: {
      active: false
    }
  };
}
function workspaceAnimationIsActive(model) {
  return !model.startupIntroComplete || model.profiler.active || model.perfVisible;
}
function initialPresentationState(snapshot) {
  return {
    footerLayout: snapshot.footerLayout ?? FOOTER_LAYOUT.Focused,
    filepathStyle: snapshot.filepathStyle ?? FILEPATH_STYLE.GitRoot,
    gitRoot: snapshot.gitRoot
  };
}

// src/app/editor-lines.ts
var LINE_FEED2 = "\n";
function normalizeLines(text) {
  const lines = text.replace(/\r\n/g, LINE_FEED2).replace(/\r/g, LINE_FEED2).split(LINE_FEED2);
  return lines.length === 0 ? [""] : lines;
}
function joinLines(lines) {
  return lines.join(LINE_FEED2);
}

// src/app/source-highlight-session.ts
var SOURCE_HIGHLIGHT_MESSAGE = "source-highlight";
var HEAD_ID_SEPARATOR = "#";
function beginSourceHighlightRefresh(model, editor, viewport2, highlighter, mapMessage) {
  if (editor == null || editor.requiresProjection === true && editor.projection == null) {
    return [clearSourceHighlight(model), []];
  }
  const requestId = model.sourceHighlightRequestId + 1;
  return [
    startSourceHighlight(model, requestId),
    [requestSourceHighlightCmd(requestId, editor, viewport2, highlighter, mapMessage)]
  ];
}
function reduceSourceHighlightMsg(model, msg) {
  if (msg.requestId !== model.sourceHighlightRequestId) {
    return model;
  }
  return Object.assign({}, model, {
    sourceHighlight: msg.info,
    sourceHighlightLoading: false
  });
}
function shouldRefreshSourceHighlight(previous, next) {
  return previous.path !== next.path || previous.lines !== next.lines || previous.scrollRow !== next.scrollRow;
}
function requestSourceHighlightCmd(requestId, editor, viewport2, highlighter, mapMessage) {
  return async () => {
    try {
      return mapMessage({
        type: SOURCE_HIGHLIGHT_MESSAGE,
        requestId,
        info: await highlighter.highlight({
          path: editor.path,
          text: editor.projection?.text ?? joinLines(editor.lines),
          startLine: highlightStartLine(editor),
          lineCount: viewport2.height,
          headId: editor.projection?.basisHeadId ?? `${editor.path}${HEAD_ID_SEPARATOR}${String(requestId)}`,
          tick: requestId,
          textStartLine: editor.projectionStartLine,
          projection: editor.projection
        })
      });
    } catch (cause) {
      return mapMessage({
        type: SOURCE_HIGHLIGHT_MESSAGE,
        requestId,
        info: {
          path: editor.path,
          partial: false,
          spans: [],
          projection: editor.projection,
          error: cause instanceof Error ? cause.message : String(cause)
        }
      });
    }
  };
}
function highlightStartLine(editor) {
  const projectionStartLine = editor.projectionStartLine;
  if (projectionStartLine == null || editor.projection == null) {
    return editor.scrollRow;
  }
  const projectionEndLine = projectionStartLine + editor.projection.text.split("\n").length - 1;
  return Math.max(projectionStartLine, Math.min(editor.scrollRow, projectionEndLine));
}
function clearSourceHighlight(model) {
  return Object.assign({}, model, {
    sourceHighlight: void 0,
    sourceHighlightLoading: false
  });
}
function startSourceHighlight(model, requestId) {
  return Object.assign({}, model, {
    sourceHighlight: void 0,
    sourceHighlightLoading: true,
    sourceHighlightRequestId: requestId
  });
}

// src/ports/graft-session.ts
var GraftProjectionSources = Object.freeze({
  SavedFile: "saved-file",
  LiveBuffer: "live-buffer",
  CurrentEchoFrontier: "current-Echo-frontier",
  ColorfulProse: "colorful-prose",
  Unavailable: "unavailable"
});
var GraftProjectionPostures = Object.freeze({
  Current: "current",
  Stale: "stale",
  Obstructed: "obstructed",
  Unavailable: "unavailable"
});
var GraftProjectionSlotStates = Object.freeze({
  NotRequested: "not_requested",
  Available: "available",
  Blocked: "blocked",
  Failed: "failed"
});

// src/adapters/web/posix-path.ts
function posixExtname(filePath) {
  const base = posixBasename(filePath);
  const dot2 = base.lastIndexOf(".");
  return dot2 > 0 ? base.slice(dot2) : "";
}
function posixBasename(filePath) {
  const trimmed = filePath.endsWith("/") && filePath.length > 1 ? filePath.slice(0, -1) : filePath;
  const idx = trimmed.lastIndexOf("/");
  return idx >= 0 ? trimmed.slice(idx + 1) : trimmed;
}
function posixDirname(filePath) {
  const trimmed = filePath.endsWith("/") && filePath.length > 1 ? filePath.slice(0, -1) : filePath;
  const idx = trimmed.lastIndexOf("/");
  if (idx < 0) return ".";
  return idx === 0 ? "/" : trimmed.slice(0, idx);
}
function posixJoin(...parts) {
  const joined = parts.filter((p) => p.length > 0).join("/");
  return normalizePosix(joined || ".");
}
function applySegment(stack, seg, mode) {
  if (!seg || seg === ".") return;
  if (seg !== "..") {
    stack.push(seg);
    return;
  }
  if (stack.length > 0 && stack[stack.length - 1] !== "..") stack.pop();
  else if (mode === "relative") stack.push("..");
}
function normalizePosix(filePath) {
  const mode = filePath.startsWith("/") ? "absolute" : "relative";
  const stack = [];
  for (const seg of filePath.split("/")) {
    applySegment(stack, seg, mode);
  }
  const res = (mode === "absolute" ? "/" : "") + stack.join("/");
  return res || (mode === "absolute" ? "/" : ".");
}
function posixIsAbsolute(filePath) {
  return filePath.startsWith("/");
}
function posixRelative(fromPath, toPath) {
  const fromParts = normalizePosix(fromPath).split("/").filter(Boolean);
  const toParts = normalizePosix(toPath).split("/").filter(Boolean);
  let i = 0;
  while (i < fromParts.length && i < toParts.length && fromParts[i] === toParts[i]) {
    i += 1;
  }
  const ups = Array.from({ length: fromParts.length - i }, () => "..");
  return [...ups, ...toParts.slice(i)].join("/");
}

// src/app/workspace/file-types.ts
var MARKDOWN_EXTENSIONS = /* @__PURE__ */ new Set([
  ".md",
  ".markdown"
]);
function isMarkdownFile(path) {
  return MARKDOWN_EXTENSIONS.has(posixExtname(path).toLowerCase());
}

// src/app/workspace/editor/key.ts
var EditorKeys = Object.freeze({
  Escape: "escape",
  Left: "left",
  Right: "right",
  Up: "up",
  Down: "down",
  Home: "home",
  End: "end",
  PageUp: "pageup",
  PageDown: "pagedown",
  Backspace: "backspace",
  Delete: "delete",
  Enter: "enter",
  Space: "space",
  Tab: "tab",
  A: "a",
  B: "b",
  C: "c",
  D: "d",
  E: "e",
  G: "g",
  H: "h",
  I: "i",
  J: "j",
  K: "k",
  L: "l",
  O: "o",
  P: "p",
  R: "r",
  U: "u",
  W: "w",
  X: "x",
  Y: "y",
  LineStart: "0",
  LineEnd: "$",
  FirstNonWhitespace: "^"
});
var PastePlacements = Object.freeze({
  Before: "before",
  After: "after"
});
var WordMotions = Object.freeze({
  Start: "w",
  End: "e"
});
var LineBoundaries = Object.freeze({
  Start: "start",
  End: "end"
});

// src/app/workspace/editor-editing-helpers.ts
var editor_editing_helpers_exports = {};
__export(editor_editing_helpers_exports, {
  WordClasses: () => WordClasses,
  applyCharwiseOperator: () => applyCharwiseOperator,
  applyLineBoundaryOperator: () => applyLineBoundaryOperator,
  applyPendingOperator: () => applyPendingOperator,
  applyWordMotionOperator: () => applyWordMotionOperator,
  backspace: () => backspace,
  changeCurrentLine: () => changeCurrentLine,
  changeToLineEnd: () => changeToLineEnd,
  clampNormalCol: () => clampNormalCol,
  classifyWordChar: () => classifyWordChar,
  commitMutation: () => commitMutation,
  currentLine: () => currentLine,
  deleteCharUnderCursor: () => deleteCharUnderCursor,
  deleteCurrentLine: () => deleteCurrentLine,
  deleteForward: () => deleteForward,
  deleteTextRange: () => deleteTextRange,
  deleteToLineEnd: () => deleteToLineEnd,
  editorText: () => editorText,
  enterInsertAfterCursor: () => enterInsertAfterCursor,
  enterInsertAtFirstNonWhitespace: () => enterInsertAtFirstNonWhitespace,
  enterInsertAtLineEnd: () => enterInsertAtLineEnd,
  enterNormalMode: () => enterNormalMode,
  insertNewline: () => insertNewline,
  insertPositionAtIndex: () => insertPositionAtIndex,
  insertText: () => insertText,
  keyToText: () => keyToText,
  leadingWhitespace: () => leadingWhitespace,
  lineStartTextIndex: () => lineStartTextIndex,
  moveCursorLeftInsert: () => moveCursorLeftInsert,
  moveCursorLeftNormal: () => moveCursorLeftNormal,
  moveCursorRightInsert: () => moveCursorRightInsert,
  moveCursorRightNormal: () => moveCursorRightNormal,
  moveCursorToBottom: () => moveCursorToBottom,
  moveCursorToFirstNonWhitespace: () => moveCursorToFirstNonWhitespace,
  moveCursorToLineEnd: () => moveCursorToLineEnd,
  moveCursorToLineStart: () => moveCursorToLineStart,
  moveCursorToNextWordStart: () => moveCursorToNextWordStart,
  moveCursorToPreviousWordStart: () => moveCursorToPreviousWordStart,
  moveCursorToTop: () => moveCursorToTop,
  moveCursorToWordEnd: () => moveCursorToWordEnd,
  moveCursorVerticalInsert: () => moveCursorVerticalInsert,
  moveCursorVerticalNormal: () => moveCursorVerticalNormal,
  nextWordStartIndex: () => nextWordStartIndex,
  normalPositionAtOrBeforeIndex: () => normalPositionAtOrBeforeIndex,
  normalTextIndex: () => normalTextIndex,
  openLineAbove: () => openLineAbove,
  openLineBelow: () => openLineBelow,
  pasteRegister: () => pasteRegister,
  previousWordStartIndex: () => previousWordStartIndex,
  replaceCurrentLine: () => replaceCurrentLine,
  wordEndIndex: () => wordEndIndex,
  yankCurrentLine: () => yankCurrentLine,
  yankTextRange: () => yankTextRange
});

// src/app/workspace/editor/model.ts
var RegisterKinds = Object.freeze({
  Char: "char",
  Line: "line"
});
var VimSearchDirections = Object.freeze({
  Backward: "backward",
  Forward: "forward"
});

// src/app/workspace/editor-editing-core.ts
var NORMAL_MODE2 = EditorModes.Normal;
var INSERT_MODE2 = EditorModes.Insert;
var SPACE_KEY = EditorKeys.Space;
var SPACE_TEXT = " ";
var LOWERCASE_A = "a";
var LOWERCASE_Z = "z";
var SINGLE_CHARACTER_KEY_LENGTH = 1;
var WordClasses = Object.freeze({
  Punct: "punct",
  Space: "space",
  Word: "word"
});
function pasteRegister(editor, placement) {
  const register = editor.register;
  if (register == null) {
    return editor;
  }
  if (register.kind === RegisterKinds.Line) {
    const index = placement === PastePlacements.Before ? editor.cursorRow : editor.cursorRow + 1;
    const inserted = register.text.split("\n");
    return commitMutation(editor, {
      lines: [...editor.lines.slice(0, index), ...inserted, ...editor.lines.slice(index)],
      cursorRow: index,
      cursorCol: 0,
      mode: NORMAL_MODE2
    });
  }
  const insertionIndex = placement === PastePlacements.Before ? normalTextIndex(editor) : normalTextIndex(editor) + (currentLine(editor).length === 0 ? 0 : 1);
  const text = editorText(editor);
  const nextText = `${text.slice(0, insertionIndex)}${register.text}${text.slice(insertionIndex)}`;
  const nextLines = normalizeLines(nextText);
  const position = normalPositionAtOrBeforeIndex(nextLines, insertionIndex + register.text.length - 1);
  return commitMutation(editor, {
    lines: nextLines,
    cursorRow: position.row,
    cursorCol: position.col,
    mode: NORMAL_MODE2
  });
}
function yankTextRange(editor, start, end, kind) {
  const text = editorText(editor);
  const from = Math.max(0, Math.min(start, end));
  const to = Math.max(from, Math.min(text.length, Math.max(start, end)));
  return {
    ...editor,
    register: {
      kind,
      text: text.slice(from, to)
    },
    pendingNormal: void 0
  };
}
function deleteTextRange(editor, start, end, options) {
  const text = editorText(editor);
  const from = Math.max(0, Math.min(start, end));
  const to = Math.max(from, Math.min(text.length, Math.max(start, end)));
  if (from === to) {
    return options.mode === INSERT_MODE2 ? { ...editor, mode: INSERT_MODE2, pendingNormal: void 0 } : editor;
  }
  const nextText = `${text.slice(0, from)}${text.slice(to)}`;
  const nextLines = normalizeLines(nextText);
  const position = options.mode === INSERT_MODE2 ? insertPositionAtIndex(nextLines, from) : normalPositionAtOrBeforeIndex(nextLines, from);
  return commitMutation(editor, {
    lines: nextLines,
    cursorRow: position.row,
    cursorCol: position.col,
    mode: options.mode,
    register: {
      kind: options.register,
      text: text.slice(from, to)
    }
  });
}
function backspace(editor) {
  if (editor.cursorCol > 0) {
    const line2 = currentLine(editor);
    const nextLine = `${line2.slice(0, editor.cursorCol - 1)}${line2.slice(editor.cursorCol)}`;
    return replaceCurrentLine(editor, {
      line: nextLine,
      cursorCol: editor.cursorCol - 1,
      dirty: true
    });
  }
  if (editor.cursorRow === 0) {
    return editor;
  }
  const prevLine = editor.lines[editor.cursorRow - 1] ?? "";
  const line = currentLine(editor);
  const nextLines = [...editor.lines.slice(0, editor.cursorRow - 1), `${prevLine}${line}`, ...editor.lines.slice(editor.cursorRow + 1)];
  return commitMutation(editor, {
    lines: nextLines,
    cursorRow: editor.cursorRow - 1,
    cursorCol: prevLine.length
  });
}
function deleteForward(editor) {
  const line = currentLine(editor);
  if (editor.cursorCol < line.length) {
    const nextLine2 = `${line.slice(0, editor.cursorCol)}${line.slice(editor.cursorCol + 1)}`;
    return replaceCurrentLine(editor, {
      line: nextLine2,
      cursorCol: editor.cursorCol,
      dirty: true
    });
  }
  if (editor.cursorRow >= editor.lines.length - 1) {
    return editor;
  }
  const nextLine = editor.lines[editor.cursorRow + 1] ?? "";
  const merged = `${line}${nextLine}`;
  const nextLines = [
    ...editor.lines.slice(0, editor.cursorRow),
    merged,
    ...editor.lines.slice(editor.cursorRow + 2)
  ];
  return commitMutation(editor, {
    lines: nextLines
  });
}
function insertNewline(editor) {
  const line = currentLine(editor);
  const before = line.slice(0, editor.cursorCol);
  const after = line.slice(editor.cursorCol);
  const nextLines = [...editor.lines.slice(0, editor.cursorRow), before, after, ...editor.lines.slice(editor.cursorRow + 1)];
  return commitMutation(editor, {
    lines: nextLines,
    cursorRow: editor.cursorRow + 1,
    cursorCol: 0
  });
}
function insertText(editor, text) {
  const line = currentLine(editor);
  const nextLine = `${line.slice(0, editor.cursorCol)}${text}${line.slice(editor.cursorCol)}`;
  return replaceCurrentLine(editor, {
    line: nextLine,
    cursorCol: editor.cursorCol + text.length,
    dirty: true
  });
}
function replaceCurrentLine(editor, options) {
  const nextLines = editor.lines.map((value, index) => index === editor.cursorRow ? options.line : value);
  return commitMutation(editor, {
    lines: nextLines,
    cursorCol: options.cursorCol,
    dirty: options.dirty || editor.dirty
  });
}
function currentLine(editor) {
  return editor.lines[editor.cursorRow] ?? "";
}
function leadingWhitespace(line) {
  return line.match(/^\s*/)?.[0] ?? "";
}
function editorText(editor) {
  return joinLines(editor.lines);
}
function lineStartTextIndex(lines, row) {
  let index = 0;
  for (let currentRow = 0; currentRow < row; currentRow += 1) {
    index += (lines[currentRow] ?? "").length;
    if (currentRow < lines.length - 1) {
      index += 1;
    }
  }
  return index;
}
function normalTextIndex(editor) {
  return lineStartTextIndex(editor.lines, editor.cursorRow) + clampNormalCol(editor.cursorCol, currentLine(editor));
}
function insertPositionAtIndex(lines, index) {
  let remaining = Math.max(0, index);
  for (let row = 0; row < lines.length; row += 1) {
    const line = lines[row] ?? "";
    if (remaining <= line.length) {
      return { row, col: remaining };
    }
    remaining -= line.length;
    if (row < lines.length - 1) {
      remaining -= 1;
    }
  }
  const lastRow = Math.max(0, lines.length - 1);
  return {
    row: lastRow,
    col: (lines[lastRow] ?? "").length
  };
}
function normalPositionAtOrBeforeIndex(lines, index) {
  const position = insertPositionAtIndex(lines, index);
  const line = lines[position.row] ?? "";
  return {
    row: position.row,
    col: line.length === 0 ? 0 : Math.min(position.col, line.length - 1)
  };
}
function nextWordStartIndex(text, index, allowEnd = false) {
  if (text.length === 0) {
    return 0;
  }
  let cursor = Math.max(0, Math.min(index, text.length - 1));
  if (classifyWordChar(text[cursor]) === WordClasses.Space) {
    cursor = skipWordClassForward(text, cursor, WordClasses.Space);
  } else {
    const currentClass = classifyWordChar(text[cursor]);
    cursor = skipWordClassForward(text, cursor, currentClass);
    cursor = skipWordClassForward(text, cursor, WordClasses.Space);
  }
  if (allowEnd) {
    return Math.max(0, Math.min(text.length, cursor));
  }
  return Math.max(0, Math.min(text.length - 1, cursor));
}
function skipWordClassForward(text, start, wordClass) {
  let cursor = start;
  while (cursor < text.length && classifyWordChar(text[cursor]) === wordClass) {
    cursor += 1;
  }
  return cursor;
}
function previousWordStartIndex(text, index) {
  if (text.length === 0) {
    return 0;
  }
  let cursor = Math.max(0, Math.min(index, text.length - 1));
  if (cursor === 0) {
    return 0;
  }
  cursor -= 1;
  while (cursor > 0 && classifyWordChar(text[cursor]) === WordClasses.Space) {
    cursor -= 1;
  }
  const currentClass = classifyWordChar(text[cursor]);
  while (cursor > 0 && classifyWordChar(text[cursor - 1]) === currentClass) {
    cursor -= 1;
  }
  return cursor;
}
function wordEndIndex(text, index) {
  if (text.length === 0) {
    return 0;
  }
  let cursor = Math.max(0, Math.min(index, text.length - 1));
  while (cursor < text.length && classifyWordChar(text[cursor]) === WordClasses.Space) {
    cursor += 1;
  }
  if (cursor >= text.length) {
    return text.length - 1;
  }
  const currentClass = classifyWordChar(text[cursor]);
  while (cursor < text.length - 1 && classifyWordChar(text[cursor + 1]) === currentClass) {
    cursor += 1;
  }
  return cursor;
}
function classifyWordChar(char) {
  if (char == null || /\s/.test(char)) {
    return WordClasses.Space;
  }
  if (/[A-Za-z0-9_]/.test(char)) {
    return WordClasses.Word;
  }
  return WordClasses.Punct;
}
function keyToText(msg) {
  if (msg.ctrl || msg.alt) {
    return void 0;
  }
  if (msg.key === SPACE_KEY) {
    return SPACE_TEXT;
  }
  if (msg.key.length !== SINGLE_CHARACTER_KEY_LENGTH) {
    return void 0;
  }
  if (msg.shift && msg.key >= LOWERCASE_A && msg.key <= LOWERCASE_Z) {
    return msg.key.toUpperCase();
  }
  return msg.key;
}
function commitMutation(editor, patch) {
  return {
    ...editor,
    ...patch,
    dirty: patch.dirty ?? true,
    pendingNormal: void 0
  };
}
function clampNormalCol(cursorCol, line) {
  if (line.length === 0) {
    return 0;
  }
  return Math.max(0, Math.min(cursorCol, line.length - 1));
}

// src/app/workspace/editor-editing-helpers.ts
var NORMAL_MODE3 = EditorModes.Normal;
var INSERT_MODE3 = EditorModes.Insert;
function applyPendingOperator(editor, operator, msg) {
  if (msg.ctrl || msg.alt) {
    return void 0;
  }
  if (!msg.shift) {
    return applyUnshiftedPendingOperator(editor, operator, msg) ?? applyLineEndPendingOperator(editor, operator, msg);
  }
  return applyLineEndPendingOperator(editor, operator, msg);
}
function applyUnshiftedPendingOperator(editor, operator, msg) {
  const lineOperator = applyRepeatedLineOperator(editor, operator, msg);
  if (lineOperator != null) {
    return lineOperator;
  }
  if (msg.key === EditorKeys.W) {
    return applyWordMotionOperator(editor, operator, WordMotions.Start);
  }
  if (msg.key === EditorKeys.E) {
    return applyWordMotionOperator(editor, operator, WordMotions.End);
  }
  if (msg.key === EditorKeys.LineStart) {
    return applyLineBoundaryOperator(editor, operator, LineBoundaries.Start);
  }
  return void 0;
}
function applyRepeatedLineOperator(editor, operator, msg) {
  if (operator === PendingOperators.Delete && msg.key === EditorKeys.D) {
    return deleteCurrentLine(editor);
  }
  if (operator === PendingOperators.Change && msg.key === EditorKeys.C) {
    return changeCurrentLine(editor);
  }
  if (operator === PendingOperators.Yank && msg.key === EditorKeys.Y) {
    return yankCurrentLine(editor);
  }
  return void 0;
}
function applyLineEndPendingOperator(editor, operator, msg) {
  return msg.key === EditorKeys.LineEnd ? applyLineBoundaryOperator(editor, operator, LineBoundaries.End) : void 0;
}
function applyWordMotionOperator(editor, operator, motion) {
  const text = editorText(editor);
  if (text.length === 0) {
    return operator === PendingOperators.Change ? { ...editor, mode: INSERT_MODE3, pendingNormal: void 0 } : editor;
  }
  const start = normalTextIndex(editor);
  const end = motion === WordMotions.Start ? nextWordStartIndex(text, start, true) : Math.min(text.length, wordEndIndex(text, start) + 1);
  const safeEnd = Math.max(start + 1, end);
  return applyCharwiseOperator(editor, operator, start, Math.min(text.length, safeEnd));
}
function applyLineBoundaryOperator(editor, operator, boundary) {
  const line = currentLine(editor);
  const lineStart = lineStartTextIndex(editor.lines, editor.cursorRow);
  const cursor = normalTextIndex(editor);
  const from = boundary === LineBoundaries.Start ? lineStart : cursor;
  const to = boundary === LineBoundaries.Start ? cursor + 1 : lineStart + line.length;
  if (from >= to) {
    return operator === PendingOperators.Change ? { ...editor, mode: INSERT_MODE3, pendingNormal: void 0 } : editor;
  }
  return applyCharwiseOperator(editor, operator, from, to);
}
function applyCharwiseOperator(editor, operator, start, end) {
  if (operator === PendingOperators.Yank) {
    return yankTextRange(editor, start, end, RegisterKinds.Char);
  }
  return deleteTextRange(editor, start, end, {
    mode: operator === PendingOperators.Change ? INSERT_MODE3 : NORMAL_MODE3,
    register: RegisterKinds.Char
  });
}
function enterNormalMode(editor) {
  const line = currentLine(editor);
  if (line.length === 0) {
    return {
      ...editor,
      mode: NORMAL_MODE3,
      cursorCol: 0,
      pendingNormal: void 0
    };
  }
  const nextCol = Math.max(0, Math.min(editor.cursorCol - 1, line.length - 1));
  return {
    ...editor,
    mode: NORMAL_MODE3,
    cursorCol: nextCol,
    pendingNormal: void 0
  };
}
function enterInsertAfterCursor(editor) {
  const line = currentLine(editor);
  const nextCol = line.length === 0 ? 0 : Math.min(editor.cursorCol + 1, line.length);
  return {
    ...editor,
    mode: INSERT_MODE3,
    cursorCol: nextCol,
    pendingNormal: void 0
  };
}
function enterInsertAtLineEnd(editor) {
  return {
    ...editor,
    mode: INSERT_MODE3,
    cursorCol: currentLine(editor).length,
    pendingNormal: void 0
  };
}
function enterInsertAtFirstNonWhitespace(editor) {
  const line = currentLine(editor);
  const match = line.match(/\S/);
  return {
    ...editor,
    mode: INSERT_MODE3,
    cursorCol: match == null ? 0 : match.index ?? 0,
    pendingNormal: void 0
  };
}
function openLineBelow(editor) {
  const nextLines = [
    ...editor.lines.slice(0, editor.cursorRow + 1),
    "",
    ...editor.lines.slice(editor.cursorRow + 1)
  ];
  return commitMutation(editor, {
    lines: nextLines,
    cursorRow: editor.cursorRow + 1,
    cursorCol: 0,
    mode: INSERT_MODE3,
    pendingNormal: void 0
  });
}
function openLineAbove(editor) {
  const nextLines = [
    ...editor.lines.slice(0, editor.cursorRow),
    "",
    ...editor.lines.slice(editor.cursorRow)
  ];
  return commitMutation(editor, {
    lines: nextLines,
    cursorRow: editor.cursorRow,
    cursorCol: 0,
    mode: INSERT_MODE3,
    pendingNormal: void 0
  });
}
function deleteCharUnderCursor(editor) {
  if (editor.readOnly) {
    return editor;
  }
  return deleteForward(editor);
}
function deleteToLineEnd(editor) {
  return deleteTextRange(
    editor,
    normalTextIndex(editor),
    lineStartTextIndex(editor.lines, editor.cursorRow) + currentLine(editor).length,
    {
      mode: NORMAL_MODE3,
      register: RegisterKinds.Char
    }
  );
}
function changeToLineEnd(editor) {
  const result = editor.readOnly ? editor : deleteToLineEnd(editor);
  return {
    ...result,
    pendingNormal: void 0,
    mode: INSERT_MODE3
  };
}
function yankCurrentLine(editor) {
  const line = currentLine(editor);
  const start = lineStartTextIndex(editor.lines, editor.cursorRow);
  return yankTextRange(editor, start, start + line.length, RegisterKinds.Line);
}
function deleteCurrentLine(editor) {
  const line = currentLine(editor);
  const start = lineStartTextIndex(editor.lines, editor.cursorRow);
  const includeLineBreak = editor.cursorRow < editor.lines.length - 1 ? 1 : 0;
  return deleteTextRange(editor, start, start + line.length + includeLineBreak, {
    mode: NORMAL_MODE3,
    register: RegisterKinds.Line
  });
}
function changeCurrentLine(editor) {
  return {
    ...deleteCurrentLine(editor),
    mode: INSERT_MODE3,
    pendingNormal: void 0
  };
}
function moveCursorLeftInsert(editor) {
  if (editor.cursorCol > 0) {
    return {
      ...editor,
      cursorCol: editor.cursorCol - 1,
      pendingNormal: void 0
    };
  }
  if (editor.cursorRow === 0) {
    return editor;
  }
  const prevLine = editor.lines[editor.cursorRow - 1] ?? "";
  return {
    ...editor,
    cursorRow: editor.cursorRow - 1,
    cursorCol: prevLine.length,
    pendingNormal: void 0
  };
}
function moveCursorRightInsert(editor) {
  const line = currentLine(editor);
  if (editor.cursorCol < line.length) {
    return {
      ...editor,
      cursorCol: editor.cursorCol + 1,
      pendingNormal: void 0
    };
  }
  if (editor.cursorRow >= editor.lines.length - 1) {
    return editor;
  }
  return {
    ...editor,
    cursorRow: editor.cursorRow + 1,
    cursorCol: 0,
    pendingNormal: void 0
  };
}
function moveCursorVerticalInsert(editor, delta) {
  const nextRow = clampIndex(editor.cursorRow + delta, editor.lines.length);
  const nextLine = editor.lines[nextRow] ?? "";
  return {
    ...editor,
    cursorRow: nextRow,
    cursorCol: Math.min(editor.cursorCol, nextLine.length),
    pendingNormal: void 0
  };
}
function moveCursorLeftNormal(editor) {
  return {
    ...editor,
    cursorCol: Math.max(0, editor.cursorCol - 1),
    pendingNormal: void 0
  };
}
function moveCursorRightNormal(editor) {
  const line = currentLine(editor);
  const maxCol = line.length === 0 ? 0 : line.length - 1;
  return {
    ...editor,
    cursorCol: Math.min(maxCol, editor.cursorCol + 1),
    pendingNormal: void 0
  };
}
function moveCursorVerticalNormal(editor, delta) {
  const nextRow = clampIndex(editor.cursorRow + delta, editor.lines.length);
  const nextLine = editor.lines[nextRow] ?? "";
  return {
    ...editor,
    cursorRow: nextRow,
    cursorCol: clampNormalCol(editor.cursorCol, nextLine),
    pendingNormal: void 0
  };
}
function moveCursorToLineStart(editor) {
  return {
    ...editor,
    cursorCol: 0,
    pendingNormal: void 0
  };
}
function moveCursorToLineEnd(editor) {
  const line = currentLine(editor);
  return {
    ...editor,
    cursorCol: line.length === 0 ? 0 : line.length - 1,
    pendingNormal: void 0
  };
}
function moveCursorToFirstNonWhitespace(editor) {
  return {
    ...editor,
    cursorCol: leadingWhitespace(currentLine(editor)).length,
    pendingNormal: void 0
  };
}
function moveCursorToTop(editor) {
  const line = editor.lines[0] ?? "";
  return {
    ...editor,
    cursorRow: 0,
    cursorCol: clampNormalCol(editor.cursorCol, line),
    pendingNormal: void 0
  };
}
function moveCursorToBottom(editor) {
  const row = Math.max(0, editor.lines.length - 1);
  const line = editor.lines[row] ?? "";
  return {
    ...editor,
    cursorRow: row,
    cursorCol: clampNormalCol(editor.cursorCol, line),
    pendingNormal: void 0
  };
}
function moveCursorToWordEnd(editor) {
  const text = editorText(editor);
  if (text.length === 0) {
    return editor;
  }
  const current = normalTextIndex(editor);
  const next = Math.min(text.length - 1, wordEndIndex(text, current));
  const nextPos = normalPositionAtOrBeforeIndex(editor.lines, next);
  return {
    ...editor,
    cursorRow: nextPos.row,
    cursorCol: nextPos.col,
    pendingNormal: void 0
  };
}
function moveCursorToNextWordStart(editor) {
  const text = editorText(editor);
  if (text.length === 0) {
    return editor;
  }
  const target = nextWordStartIndex(text, normalTextIndex(editor));
  const position = normalPositionAtOrBeforeIndex(editor.lines, target);
  return {
    ...editor,
    cursorRow: position.row,
    cursorCol: position.col,
    pendingNormal: void 0
  };
}
function moveCursorToPreviousWordStart(editor) {
  const text = editorText(editor);
  if (text.length === 0) {
    return editor;
  }
  const target = previousWordStartIndex(text, normalTextIndex(editor));
  const position = normalPositionAtOrBeforeIndex(editor.lines, target);
  return {
    ...editor,
    cursorRow: position.row,
    cursorCol: position.col,
    pendingNormal: void 0
  };
}

// src/app/workspace/vim-grammar-vocabulary.ts
var VimGrammarTokenKinds = Object.freeze({
  CommandLineInvocation: "commandLineInvocation",
  CommandLineText: "commandLineText",
  Count: "count",
  MacroControl: "macroControl",
  Mark: "mark",
  ModeSwitch: "modeSwitch",
  Motion: "motion",
  Operator: "operator",
  Prefix: "prefix",
  Register: "register",
  TextObject: "textObject",
  Unknown: "unknown",
  VisualPrefix: "visualPrefix"
});
var VimOperatorNames = Object.freeze({
  Change: "change",
  ChangeToLineEnd: "changeToLineEnd",
  Delete: "delete",
  DeleteChar: "deleteChar",
  DeleteToLineEnd: "deleteToLineEnd",
  Filter: "filter",
  Format: "format",
  Indent: "indent",
  JoinNoSpace: "joinNoSpace",
  JoinWithSpace: "joinWithSpace",
  Lowercase: "lowercase",
  Outdent: "outdent",
  PutAfter: "putAfter",
  PutBefore: "putBefore",
  SwapCase: "swapCase",
  Uppercase: "uppercase",
  Yank: "yank",
  YankLine: "yankLine"
});
var VimRepeatKey = ".";
var VimModeSwitchNames = Object.freeze({
  InsertAfter: "insertAfter",
  InsertBefore: "insertBefore",
  InsertFirstNonWhitespace: "insertFirstNonWhitespace",
  InsertLineEnd: "insertLineEnd",
  OpenLineAbove: "openLineAbove",
  OpenLineBelow: "openLineBelow",
  Replace: "replace"
});
var VimMarkActionNames = Object.freeze({
  JumpExact: "jumpExact",
  JumpLine: "jumpLine",
  Set: "set"
});
var REGISTER_PREFIX = '"';
var COMMAND_LINE_PREFIX = ":";
var COMMAND_LINE_ACCEPT_KEY = "enter";
var MACRO_RECORD_KEY = "q";
var MACRO_REPLAY_KEY = "@";
var MARK_EXACT_JUMP_KEY = "`";
var MARK_LINE_JUMP_KEY = "'";
var MARK_SET_KEY = "m";
var CTRL_V_KEY = "ctrl-v";
var ZERO_KEY = "0";
var COUNT_MIN = "1";
var COUNT_MAX = "9";
var G_PREFIX = "g";
var SECTION_BACKWARD_PREFIX = "[";
var SECTION_FORWARD_PREFIX = "]";
var TEXT_OBJECT_AROUND_PREFIX = "a";
var TEXT_OBJECT_INNER_PREFIX = "i";
var TEXT_OBJECT_AROUND_SCOPE = "around";
var TEXT_OBJECT_INNER_SCOPE = "inner";
var REGISTER_NAMES = new Set('"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_-+*='.split(""));
var MARK_NAMES = new Set("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".split(""));
var LINEWISE_OPERATOR_KEYS = /* @__PURE__ */ new Set(["c", "d", "y"]);
var INCOMPLETE_PREFIX_KEYS = /* @__PURE__ */ new Set([G_PREFIX, SECTION_BACKWARD_PREFIX, SECTION_FORWARD_PREFIX]);
var SINGLE_OPERATORS = /* @__PURE__ */ new Map([
  ["!", "filter"],
  ["<", "outdent"],
  ["=", "format"],
  [">", "indent"],
  ["C", "changeToLineEnd"],
  ["D", "deleteToLineEnd"],
  ["J", "joinWithSpace"],
  ["P", "putBefore"],
  ["Y", "yankLine"],
  ["c", "change"],
  ["d", "delete"],
  ["p", "putAfter"],
  ["x", "deleteChar"],
  ["y", "yank"]
]);
var G_OPERATORS = /* @__PURE__ */ new Map([
  ["gJ", "joinNoSpace"],
  ["gU", "uppercase"],
  ["gq", "format"],
  ["gu", "lowercase"],
  ["g~", "swapCase"]
]);
var SINGLE_MOTIONS = /* @__PURE__ */ new Map([
  ["$", "lineEnd"],
  ["%", "matchingPair"],
  ["0", "lineStart"],
  ["B", "WORDBackward"],
  ["E", "WORDEnd"],
  ["G", "fileBottom"],
  ["N", "previousSearch"],
  ["W", "WORDForward"],
  ["^", "firstNonWhitespace"],
  ["b", "wordBackward"],
  ["e", "wordEnd"],
  ["h", "charLeft"],
  ["j", "lineDown"],
  ["k", "lineUp"],
  ["l", "charRight"],
  ["n", "nextSearch"],
  ["w", "wordForward"],
  ["{", "paragraphBackward"],
  ["}", "paragraphForward"]
]);
var DOUBLE_MOTIONS = /* @__PURE__ */ new Map([
  ["[[", "sectionBackward"],
  ["]]", "sectionForward"],
  ["g#", "symbolBackward"],
  ["g*", "symbolForward"],
  ["gg", "fileTop"]
]);
var TEXT_OBJECTS = /* @__PURE__ */ new Map([
  ['"', "doubleQuote"],
  ["'", "singleQuote"],
  ["(", "paren"],
  [")", "paren"],
  ["<", "angle"],
  [">", "angle"],
  ["B", "brace"],
  ["W", "WORD"],
  ["[", "bracket"],
  ["]", "bracket"],
  ["`", "backtick"],
  ["b", "paren"],
  ["p", "paragraph"],
  ["s", "sentence"],
  ["w", "word"],
  ["{", "brace"],
  ["}", "brace"]
]);
var MODE_SWITCHES = /* @__PURE__ */ new Map([
  ["A", "insertLineEnd"],
  ["I", "insertFirstNonWhitespace"],
  ["O", "openLineAbove"],
  ["R", "replace"],
  ["a", "insertAfter"],
  ["i", "insertBefore"],
  ["o", "openLineBelow"]
]);
var VISUAL_PREFIXES = /* @__PURE__ */ new Map([
  ["V", "line"],
  ["v", "char"],
  [CTRL_V_KEY, "block"]
]);

// src/app/workspace/vim-grammar.ts
var TOKEN_READERS = [
  readCommandLine,
  readCount,
  readRegister,
  readTextObject,
  readMacro,
  readMark,
  readDoubleMotion,
  readGOperator,
  readLineOperator
];
var MAPPED_TOKEN_READERS = [
  mappedOperator,
  mappedMotion,
  mappedModeSwitch,
  mappedVisualPrefix,
  readPrefix
];
function tokenizeVimKeys(keys) {
  const tokens = [];
  let index = 0;
  while (index < keys.length) {
    const read = readToken(keys, index);
    tokens.push(...read.tokens);
    index = read.nextIndex;
  }
  return tokens;
}
function readToken(keys, index) {
  for (const reader of TOKEN_READERS) {
    const read = reader(keys, index);
    if (read != null) {
      return read;
    }
  }
  return readMappedToken(keys[index] ?? "", index) ?? singleToken(unknownToken(keys[index] ?? "", index), index + 1);
}
function readCommandLine(keys, index) {
  if (keys[index] !== COMMAND_LINE_PREFIX) {
    return void 0;
  }
  const tokens = [commandLineInvocationToken(index)];
  const raw = keys.slice(index + 1);
  if (raw.length > 0) {
    tokens.push(commandLineTextToken(raw, index + 1));
  }
  return { tokens, nextIndex: keys.length };
}
function readCount(keys, index) {
  const key = keys[index] ?? "";
  if (!isCountStartKey(key)) {
    return void 0;
  }
  const raw = countRaw(keys, index);
  return singleToken(countToken(raw, index), index + raw.length);
}
function readRegister(keys, index) {
  if (keys[index] !== REGISTER_PREFIX) {
    return void 0;
  }
  const name = keys[index + 1];
  if (name == null || !REGISTER_NAMES.has(name)) {
    return singleToken(prefixToken(REGISTER_PREFIX, index), index + 1);
  }
  return singleToken(registerToken(name, index), index + 2);
}
function readTextObject(keys, index) {
  const scope2 = textObjectScope(keys[index]);
  const target = TEXT_OBJECTS.get(keys[index + 1] ?? "");
  if (scope2 == null || target == null) {
    return void 0;
  }
  return singleToken(textObjectToken(scope2, target, keys.slice(index, index + 2), index), index + 2);
}
function readMacro(keys, index) {
  const key = keys[index] ?? "";
  const next = keys[index + 1];
  if (key === MACRO_REPLAY_KEY) {
    return readMacroReplay(next, index);
  }
  if (key !== MACRO_RECORD_KEY) {
    return void 0;
  }
  return next != null && REGISTER_NAMES.has(next) ? singleToken(macroToken("record", [key, next], index, next), index + 2) : singleToken(prefixToken(key, index), index + 1);
}
function readMark(keys, index) {
  const key = keys[index] ?? "";
  const next = keys[index + 1];
  if (!isMarkPrefix(key)) {
    return void 0;
  }
  if (next == null) {
    return singleToken(prefixToken(key, index), index + 1);
  }
  if (!MARK_NAMES.has(next)) {
    return void 0;
  }
  return singleToken(markToken(markAction(key), [key, next], index, next), index + 2);
}
function readMacroReplay(next, index) {
  if (next === MACRO_REPLAY_KEY) {
    return singleToken(macroToken("replayLast", [MACRO_REPLAY_KEY, next], index), index + 2);
  }
  return next != null && REGISTER_NAMES.has(next) ? singleToken(macroToken("replay", [MACRO_REPLAY_KEY, next], index, next), index + 2) : singleToken(prefixToken(MACRO_REPLAY_KEY, index), index + 1);
}
function readDoubleMotion(keys, index) {
  const raw = `${keys[index] ?? ""}${keys[index + 1] ?? ""}`;
  const motion = DOUBLE_MOTIONS.get(raw);
  return motion == null ? void 0 : singleToken(motionToken(motion, raw.split(""), index), index + 2);
}
function readGOperator(keys, index) {
  const raw = `${keys[index] ?? ""}${keys[index + 1] ?? ""}`;
  const operator = G_OPERATORS.get(raw);
  return operator == null ? void 0 : singleToken(operatorToken(operator, raw.split(""), index), index + 2);
}
function readLineOperator(keys, index) {
  const key = keys[index] ?? "";
  const operator = SINGLE_OPERATORS.get(key);
  if (operator == null || keys[index + 1] !== key || !LINEWISE_OPERATOR_KEYS.has(key)) {
    return void 0;
  }
  return {
    tokens: [operatorToken(operator, [key], index), motionToken("lineCurrent", [key], index + 1)],
    nextIndex: index + 2
  };
}
function readMappedToken(key, index) {
  for (const reader of MAPPED_TOKEN_READERS) {
    const read = reader(key, index);
    if (read != null) {
      return read;
    }
  }
  return void 0;
}
function mappedOperator(key, index) {
  const operator = SINGLE_OPERATORS.get(key);
  return operator == null ? void 0 : singleToken(operatorToken(operator, [key], index), index + 1);
}
function mappedMotion(key, index) {
  const motion = SINGLE_MOTIONS.get(key);
  return motion == null ? void 0 : singleToken(motionToken(motion, [key], index), index + 1);
}
function mappedModeSwitch(key, index) {
  const modeSwitch = MODE_SWITCHES.get(key);
  return modeSwitch == null ? void 0 : singleToken(modeSwitchToken(modeSwitch, key, index), index + 1);
}
function mappedVisualPrefix(key, index) {
  const visualMode = VISUAL_PREFIXES.get(key);
  return visualMode == null ? void 0 : singleToken(visualPrefixToken(visualMode, key, index), index + 1);
}
function readPrefix(key, index) {
  return INCOMPLETE_PREFIX_KEYS.has(key) ? singleToken(prefixToken(key, index), index + 1) : void 0;
}
function singleToken(token, nextIndex) {
  return { tokens: [token], nextIndex };
}
function countRaw(keys, index) {
  const raw = [];
  let cursor = index;
  while (isDigitKey(keys[cursor] ?? "")) {
    raw.push(keys[cursor] ?? "");
    cursor += 1;
  }
  return raw;
}
function isDigitKey(key) {
  return key >= ZERO_KEY && key <= COUNT_MAX;
}
function isCountStartKey(key) {
  return key >= COUNT_MIN && key <= COUNT_MAX;
}
function textObjectScope(key) {
  if (key === TEXT_OBJECT_AROUND_PREFIX) {
    return TEXT_OBJECT_AROUND_SCOPE;
  }
  return key === TEXT_OBJECT_INNER_PREFIX ? TEXT_OBJECT_INNER_SCOPE : void 0;
}
function isMarkPrefix(key) {
  return key === MARK_SET_KEY || key === MARK_EXACT_JUMP_KEY || key === MARK_LINE_JUMP_KEY;
}
function markAction(key) {
  if (key === MARK_EXACT_JUMP_KEY) {
    return VimMarkActionNames.JumpExact;
  }
  return key === MARK_LINE_JUMP_KEY ? VimMarkActionNames.JumpLine : VimMarkActionNames.Set;
}
function countToken(raw, at) {
  return { kind: "count", raw, at, value: Number(raw.join("")) };
}
function registerToken(register, at) {
  return { kind: "register", raw: [REGISTER_PREFIX, register], at, register };
}
function operatorToken(operator, raw, at) {
  return { kind: "operator", raw, at, operator };
}
function motionToken(motion, raw, at) {
  return { kind: "motion", raw, at, motion };
}
function textObjectToken(scope2, target, raw, at) {
  return { kind: "textObject", raw, at, scope: scope2, target };
}
function modeSwitchToken(modeSwitch, key, at) {
  return { kind: "modeSwitch", raw: [key], at, modeSwitch };
}
function visualPrefixToken(visualMode, key, at) {
  return { kind: "visualPrefix", raw: [key], at, visualMode };
}
function commandLineInvocationToken(at) {
  return { kind: "commandLineInvocation", raw: [COMMAND_LINE_PREFIX], at };
}
function commandLineTextToken(raw, at) {
  return { kind: "commandLineText", raw, at, text: commandLineText(raw) };
}
function commandLineText(raw) {
  return raw[raw.length - 1] === COMMAND_LINE_ACCEPT_KEY ? raw.slice(0, -1).join("") : raw.join("");
}
function macroToken(control, raw, at, register) {
  return register == null ? { kind: "macroControl", raw, at, control } : { kind: "macroControl", raw, at, control, register };
}
function markToken(action, raw, at, mark) {
  return { kind: "mark", raw, at, action, mark };
}
function prefixToken(prefix, at) {
  return { kind: "prefix", raw: [prefix], at, prefix };
}
function unknownToken(key, at) {
  return { kind: "unknown", raw: [key], at };
}

// src/app/workspace/vim-chord-token-guards.ts
function isCommandLineInvocationToken(token) {
  return token?.kind === VimGrammarTokenKinds.CommandLineInvocation;
}
function isCommandLineTextToken(token) {
  return token?.kind === VimGrammarTokenKinds.CommandLineText;
}
function isCountToken(token) {
  return token?.kind === VimGrammarTokenKinds.Count;
}
function isRegisterToken(token) {
  return token?.kind === VimGrammarTokenKinds.Register;
}
function isOperatorToken(token) {
  return token?.kind === VimGrammarTokenKinds.Operator;
}
function isMotionToken(token) {
  return token?.kind === VimGrammarTokenKinds.Motion;
}
function isTextObjectToken(token) {
  return token?.kind === VimGrammarTokenKinds.TextObject;
}
function isModeSwitchToken(token) {
  return token?.kind === VimGrammarTokenKinds.ModeSwitch;
}
function isVisualPrefixToken(token) {
  return token?.kind === VimGrammarTokenKinds.VisualPrefix;
}
function isMacroControlToken(token) {
  return token?.kind === VimGrammarTokenKinds.MacroControl;
}
function isMarkToken(token) {
  return token?.kind === VimGrammarTokenKinds.Mark;
}
function isPrefixToken(token) {
  return token?.kind === VimGrammarTokenKinds.Prefix;
}
function isUnknownToken(token) {
  return token?.kind === VimGrammarTokenKinds.Unknown;
}

// src/app/workspace/vim-chord-syntax.ts
var VimChordSyntaxKinds = Object.freeze({
  Complete: "complete",
  Invalid: "invalid",
  Pending: "pending"
});
var VimChordSyntaxFamilies = Object.freeze({
  CommandLine: "commandLine",
  Macro: "macro",
  Mark: "mark",
  ModeSwitch: "modeSwitch",
  Modifier: "modifier",
  Motion: "motion",
  OperatorCommand: "operatorCommand",
  OperatorMotion: "operatorMotion",
  OperatorTextObject: "operatorTextObject",
  Prefix: "prefix",
  Put: "put",
  TextObject: "textObject",
  Unknown: "unknown",
  VisualPrefix: "visualPrefix"
});
var VimChordObstructions = Object.freeze({
  Empty: "empty",
  StrayTextObject: "strayTextObject",
  TrailingTokens: "trailingTokens",
  UnexpectedCommandLineToken: "unexpectedCommandLineToken",
  UnexpectedOperatorTarget: "unexpectedOperatorTarget",
  UnknownToken: "unknownToken"
});
var KIND_COMPLETE = VimChordSyntaxKinds.Complete;
var KIND_INVALID = VimChordSyntaxKinds.Invalid;
var KIND_PENDING = VimChordSyntaxKinds.Pending;
var FAMILY_COMMAND_LINE = VimChordSyntaxFamilies.CommandLine;
var FAMILY_MACRO = VimChordSyntaxFamilies.Macro;
var FAMILY_MARK = VimChordSyntaxFamilies.Mark;
var FAMILY_MODE_SWITCH = VimChordSyntaxFamilies.ModeSwitch;
var FAMILY_MODIFIER = VimChordSyntaxFamilies.Modifier;
var FAMILY_MOTION = VimChordSyntaxFamilies.Motion;
var FAMILY_OPERATOR_COMMAND = VimChordSyntaxFamilies.OperatorCommand;
var FAMILY_OPERATOR_MOTION = VimChordSyntaxFamilies.OperatorMotion;
var FAMILY_OPERATOR_TEXT_OBJECT = VimChordSyntaxFamilies.OperatorTextObject;
var FAMILY_PREFIX = VimChordSyntaxFamilies.Prefix;
var FAMILY_PUT = VimChordSyntaxFamilies.Put;
var FAMILY_TEXT_OBJECT = VimChordSyntaxFamilies.TextObject;
var FAMILY_UNKNOWN = VimChordSyntaxFamilies.Unknown;
var FAMILY_VISUAL_PREFIX = VimChordSyntaxFamilies.VisualPrefix;
var OBSTRUCTION_EMPTY = VimChordObstructions.Empty;
var OBSTRUCTION_STRAY_TEXT_OBJECT = VimChordObstructions.StrayTextObject;
var OBSTRUCTION_TRAILING_TOKENS = VimChordObstructions.TrailingTokens;
var OBSTRUCTION_UNEXPECTED_COMMAND_LINE = VimChordObstructions.UnexpectedCommandLineToken;
var OBSTRUCTION_UNEXPECTED_OPERATOR_TARGET = VimChordObstructions.UnexpectedOperatorTarget;
var OBSTRUCTION_UNKNOWN_TOKEN = VimChordObstructions.UnknownToken;
var OPERATOR_PUT_AFTER = VimOperatorNames.PutAfter;
var OPERATOR_PUT_BEFORE = VimOperatorNames.PutBefore;
var STANDALONE_OPERATORS = /* @__PURE__ */ new Set([
  VimOperatorNames.ChangeToLineEnd,
  VimOperatorNames.DeleteChar,
  VimOperatorNames.DeleteToLineEnd,
  VimOperatorNames.JoinNoSpace,
  VimOperatorNames.JoinWithSpace,
  VimOperatorNames.PutAfter,
  VimOperatorNames.PutBefore,
  VimOperatorNames.YankLine
]);
var COMMAND_LINE_TEXT_INDEX = 1;
var COMMAND_LINE_COMPLETE_TOKEN_COUNT = 2;
var COMMAND_LINE_ACCEPT_MISSING = -1;
var EMPTY_MODIFIER_FIELDS = Object.freeze({});
var EMPTY_PAYLOAD_FIELDS = Object.freeze({});
function parseVimChordSyntax(keys) {
  return parseTokenSyntax(tokenizeVimKeys(keys), keys.slice());
}
function parseTokenSyntax(tokens, keys) {
  if (tokens.length <= 0) {
    return invalidSyntax(emptyDraft(keys, tokens));
  }
  if (isCommandLineInvocationToken(tokens[0])) {
    return parseCommandLineSyntax(keys, tokens);
  }
  const context = parserContext(keys, tokens);
  return parsePrimarySyntax(context);
}
function parsePrimarySyntax(context) {
  const primary = context.tokens[context.primaryIndex];
  if (primary == null) {
    return pendingSyntax(baseDraft(context, FAMILY_MODIFIER));
  }
  if (isUnknownToken(primary)) {
    return invalidSyntax(baseDraft(context, FAMILY_UNKNOWN, OBSTRUCTION_UNKNOWN_TOKEN));
  }
  if (isOperatorToken(primary)) {
    return parseOperatorSyntax(context, primary);
  }
  return parseNonOperatorSyntax(context, primary);
}
function parseNonOperatorSyntax(context, token) {
  if (isMotionToken(token)) {
    return completeLeaf(context, FAMILY_MOTION, { motion: token.motion });
  }
  if (isModeSwitchToken(token)) {
    return completeLeaf(context, FAMILY_MODE_SWITCH, { modeSwitch: token.modeSwitch });
  }
  if (isVisualPrefixToken(token)) {
    return completeLeaf(context, FAMILY_VISUAL_PREFIX, { visualMode: token.visualMode });
  }
  if (isMacroControlToken(token)) {
    return completeLeaf(context, FAMILY_MACRO, { macro: macroSyntax(token) });
  }
  if (isMarkToken(token)) {
    return completeLeaf(context, FAMILY_MARK, { mark: markSyntax(token) });
  }
  return parseNonActionSyntax(context, token);
}
function parseNonActionSyntax(context, token) {
  if (isPrefixToken(token)) {
    return pendingSyntax(baseDraft(context, FAMILY_PREFIX));
  }
  if (isTextObjectToken(token)) {
    return invalidSyntax(textObjectDraft(context, token, OBSTRUCTION_STRAY_TEXT_OBJECT));
  }
  return invalidSyntax(baseDraft(context, FAMILY_UNKNOWN, OBSTRUCTION_UNKNOWN_TOKEN));
}
function parseOperatorSyntax(context, operator) {
  const target = context.tokens[context.primaryIndex + 1];
  if (target == null) {
    return isStandaloneOperator(operator.operator) ? completeOperatorCommand(context, operator) : pendingSyntax(operatorDraft(context, operator, FAMILY_OPERATOR_COMMAND));
  }
  if (isMotionToken(target)) {
    return completeOperatorTarget(context, operator, target);
  }
  if (isTextObjectToken(target)) {
    return completeOperatorTextObject(context, operator, target);
  }
  if (!isStandaloneOperator(operator.operator) && isPendingTextObjectScopeToken(target)) {
    return pendingSyntax(operatorDraft(context, operator, FAMILY_OPERATOR_COMMAND));
  }
  if (isStandaloneOperator(operator.operator)) {
    return completeOperatorCommand(context, operator);
  }
  return invalidSyntax(operatorDraft(context, operator, FAMILY_OPERATOR_COMMAND, OBSTRUCTION_UNEXPECTED_OPERATOR_TARGET));
}
function completeOperatorTarget(context, operator, motion) {
  return completeOrTrailing(context, context.primaryIndex + 2, {
    ...operatorDraft(context, operator, FAMILY_OPERATOR_MOTION),
    motion: motion.motion
  });
}
function completeOperatorTextObject(context, operator, textObject) {
  return completeOrTrailing(context, context.primaryIndex + 2, {
    ...operatorDraft(context, operator, FAMILY_OPERATOR_TEXT_OBJECT),
    textObject: textObjectSyntax(textObject)
  });
}
function completeOperatorCommand(context, operator) {
  return completeOrTrailing(context, context.primaryIndex + 1, operatorDraft(context, operator, operatorFamily(operator)));
}
function completeLeaf(context, family, payload) {
  return completeOrTrailing(context, context.primaryIndex + 1, {
    ...baseDraft(context, family),
    ...payload
  });
}
function completeOrTrailing(context, consumed, draft) {
  return consumed < context.tokens.length ? invalidSyntax({ ...draft, obstruction: OBSTRUCTION_TRAILING_TOKENS }) : completeSyntax(draft);
}
function parseCommandLineSyntax(keys, tokens) {
  const modifiers = { index: 0 };
  const textToken = tokens[COMMAND_LINE_TEXT_INDEX];
  const draft = { family: FAMILY_COMMAND_LINE, keys, modifiers, tokens };
  if (textToken == null) {
    return pendingSyntax(draft);
  }
  if (!isCommandLineTextToken(textToken) || tokens.length !== COMMAND_LINE_COMPLETE_TOKEN_COUNT) {
    return invalidSyntax({ ...draft, obstruction: OBSTRUCTION_UNEXPECTED_COMMAND_LINE });
  }
  const acceptIndex = commandLineAcceptIndex(textToken.raw);
  if (acceptIndex === COMMAND_LINE_ACCEPT_MISSING) {
    return pendingSyntax({ ...draft, commandLine: { text: textToken.text } });
  }
  if (acceptIndex < textToken.raw.length - 1) {
    return invalidSyntax({ ...draft, obstruction: OBSTRUCTION_UNEXPECTED_COMMAND_LINE });
  }
  return completeSyntax({ ...draft, commandLine: { text: textToken.text } });
}
function parserContext(keys, tokens) {
  const modifiers = readModifiers(tokens);
  return { keys, modifiers, primaryIndex: modifiers.index, tokens };
}
function readModifiers(tokens) {
  let count;
  let register;
  let index = 0;
  while (index < tokens.length && canReadModifier(tokens[index], count, register)) {
    const token = tokens[index];
    count = isCountToken(token) ? token.value : count;
    register = isRegisterToken(token) ? token.register : register;
    index += 1;
  }
  return { count, index, register };
}
function canReadModifier(token, count, register) {
  return isCountToken(token) && count == null || isRegisterToken(token) && register == null;
}
function baseDraft(context, family, obstruction) {
  return { family, keys: context.keys, modifiers: context.modifiers, obstruction, tokens: context.tokens };
}
function emptyDraft(keys, tokens) {
  return {
    family: FAMILY_UNKNOWN,
    keys,
    modifiers: { index: 0 },
    obstruction: OBSTRUCTION_EMPTY,
    tokens
  };
}
function operatorDraft(context, token, family, obstruction) {
  return { ...baseDraft(context, family, obstruction), operator: token.operator };
}
function textObjectDraft(context, token, obstruction) {
  return { ...baseDraft(context, FAMILY_TEXT_OBJECT, obstruction), textObject: textObjectSyntax(token) };
}
function completeSyntax(draft) {
  return syntaxWithKind(KIND_COMPLETE, draft);
}
function pendingSyntax(draft) {
  return syntaxWithKind(KIND_PENDING, draft);
}
function invalidSyntax(draft) {
  return syntaxWithKind(KIND_INVALID, draft);
}
function syntaxWithKind(kind, draft) {
  return {
    kind,
    family: draft.family,
    keys: draft.keys,
    tokens: draft.tokens,
    ...modifierFields(draft.modifiers),
    ...payloadFields(draft)
  };
}
function modifierFields(modifiers) {
  return {
    ...modifiers.count == null ? EMPTY_MODIFIER_FIELDS : { count: modifiers.count },
    ...modifiers.register == null ? EMPTY_MODIFIER_FIELDS : { register: modifiers.register }
  };
}
function payloadFields(draft) {
  return {
    ...optionalField("operator", draft.operator),
    ...optionalField("motion", draft.motion),
    ...optionalField("textObject", draft.textObject),
    ...optionalField("modeSwitch", draft.modeSwitch),
    ...optionalField("visualMode", draft.visualMode),
    ...optionalField("commandLine", draft.commandLine),
    ...optionalField("macro", draft.macro),
    ...optionalField("mark", draft.mark),
    ...optionalField("obstruction", draft.obstruction)
  };
}
function optionalField(key, value) {
  return value == null ? EMPTY_PAYLOAD_FIELDS : { [key]: value };
}
function commandLineAcceptIndex(raw) {
  return raw.indexOf(COMMAND_LINE_ACCEPT_KEY);
}
function operatorFamily(operator) {
  return isPutOperator(operator.operator) ? FAMILY_PUT : FAMILY_OPERATOR_COMMAND;
}
function isStandaloneOperator(operator) {
  return STANDALONE_OPERATORS.has(operator);
}
function isPutOperator(operator) {
  return operator === OPERATOR_PUT_AFTER || operator === OPERATOR_PUT_BEFORE;
}
function isPendingTextObjectScopeToken(token) {
  return token?.raw[0] === TEXT_OBJECT_AROUND_PREFIX || token?.raw[0] === TEXT_OBJECT_INNER_PREFIX;
}
function macroSyntax(token) {
  return token.register == null ? { control: token.control } : { control: token.control, register: token.register };
}
function markSyntax(token) {
  return { action: token.action, mark: token.mark };
}
function textObjectSyntax(token) {
  return { scope: token.scope, target: token.target };
}

// src/app/workspace/vim-editor-operators.ts
var EMPTY_TEXT = "";
var FIRST_INDEX2 = 0;
var LINE_BREAK_LENGTH = 1;
var JOINED_LINE_SKIP = 2;
var NORMAL_MODE4 = EditorModes.Normal;
var INSERT_MODE4 = EditorModes.Insert;
var SINGLE_SPACE = " ";
var VIM_CASE_LOWERCASE = "lowercase";
var VIM_CASE_SWAP = "swapCase";
var VIM_CASE_UPPERCASE = "uppercase";
var VIM_JOIN_SPACED = "spaced";
var VIM_MARK_JUMP_EXACT = "exact";
function applyVimCaseTransform(editor, range, transform2) {
  const text = editorText(editor);
  const from = boundedRangeStart(text, range);
  const to = boundedRangeEnd(text, range, from);
  if (from === to) {
    return editor;
  }
  const original = text.slice(from, to);
  const replacement = transformText(original, transform2);
  if (replacement === original) {
    return editor;
  }
  const nextText = `${text.slice(FIRST_INDEX2, from)}${replacement}${text.slice(to)}`;
  const nextLines = normalizeLines(nextText);
  const position = normalPositionAtOrBeforeIndex(nextLines, from);
  return commitMutation(editor, {
    lines: nextLines,
    cursorRow: position.row,
    cursorCol: position.col,
    mode: NORMAL_MODE4
  });
}
function isVimCaseTransformOperator(operator) {
  return operator === VIM_CASE_UPPERCASE || operator === VIM_CASE_LOWERCASE || operator === VIM_CASE_SWAP;
}
function vimCaseTransformForOperator(operator) {
  if (operator === VIM_CASE_UPPERCASE) {
    return VIM_CASE_UPPERCASE;
  }
  return operator === VIM_CASE_LOWERCASE ? VIM_CASE_LOWERCASE : VIM_CASE_SWAP;
}
function applyVimMarkCommand(editor, mark, basisDigest3) {
  if (mark == null) {
    return editor;
  }
  if (mark.action === VimMarkActionNames.Set) {
    return setVimMark(editor, mark.mark, basisDigest3);
  }
  if (mark.action === VimMarkActionNames.JumpExact) {
    return jumpToVimMark(editor, mark.mark, VIM_MARK_JUMP_EXACT);
  }
  return mark.action === VimMarkActionNames.JumpLine ? jumpToVimMark(editor, mark.mark, "line") : editor;
}
function applyVimModeSwitch(editor, modeSwitch) {
  if (modeSwitch === VimModeSwitchNames.InsertBefore) {
    return { ...editor, mode: INSERT_MODE4, pendingNormal: void 0 };
  }
  if (modeSwitch === VimModeSwitchNames.InsertAfter) {
    return enterInsertAfterCursor(editor);
  }
  if (modeSwitch === VimModeSwitchNames.InsertLineEnd) {
    return enterInsertAtLineEnd(editor);
  }
  if (modeSwitch === VimModeSwitchNames.InsertFirstNonWhitespace) {
    return enterInsertAtFirstNonWhitespace(editor);
  }
  if (modeSwitch === VimModeSwitchNames.OpenLineAbove) {
    return openLineAbove(editor);
  }
  return modeSwitch === VimModeSwitchNames.OpenLineBelow ? openLineBelow(editor) : editor;
}
function applyVimJoinCurrentLine(editor, spacing) {
  if (editor.cursorRow >= editor.lines.length - LINE_BREAK_LENGTH) {
    return editor;
  }
  const current = editor.lines[editor.cursorRow] ?? EMPTY_TEXT;
  const next = editor.lines[editor.cursorRow + LINE_BREAK_LENGTH] ?? EMPTY_TEXT;
  const joined = joinedLineText(current, next, spacing);
  return commitMutation(editor, {
    lines: [
      ...editor.lines.slice(FIRST_INDEX2, editor.cursorRow),
      joined,
      ...editor.lines.slice(editor.cursorRow + JOINED_LINE_SKIP)
    ],
    cursorCol: clampNormalCol(joinCursorColumn(current, spacing), joined),
    mode: NORMAL_MODE4
  });
}
function setVimMark(editor, mark, basisDigest3) {
  return {
    ...editor,
    marks: {
      ...editor.marks ?? {},
      [mark]: {
        basisDigest: basisDigest3,
        column: editor.cursorCol,
        row: editor.cursorRow
      }
    },
    pendingNormal: void 0,
    pendingVimKeys: void 0
  };
}
function jumpToVimMark(editor, mark, mode) {
  const target = editor.marks?.[mark];
  if (target == null) {
    return editor;
  }
  const row = boundedRow(editor, target.row);
  const line = editor.lines[row] ?? EMPTY_TEXT;
  const column = mode === VIM_MARK_JUMP_EXACT ? clampNormalCol(target.column, line) : leadingWhitespace(line).length;
  return {
    ...editor,
    cursorRow: row,
    cursorCol: clampNormalCol(column, line),
    pendingNormal: void 0,
    pendingVimKeys: void 0
  };
}
function transformText(text, transform2) {
  if (transform2 === VIM_CASE_UPPERCASE) {
    return text.toUpperCase();
  }
  if (transform2 === VIM_CASE_LOWERCASE) {
    return text.toLowerCase();
  }
  return Array.from(text, swapCaseChar).join(EMPTY_TEXT);
}
function joinedLineText(current, next, spacing) {
  return spacing === VIM_JOIN_SPACED ? spacedJoinedLineText(current, next) : `${current}${next}`;
}
function spacedJoinedLineText(current, next) {
  const currentTrimmed = current.trimEnd();
  const nextTrimmed = next.trimStart();
  return `${currentTrimmed}${joinSeparator(currentTrimmed, nextTrimmed)}${nextTrimmed}`;
}
function joinSeparator(current, next) {
  return current.length > EMPTY_TEXT.length && next.length > EMPTY_TEXT.length ? SINGLE_SPACE : EMPTY_TEXT;
}
function joinCursorColumn(current, spacing) {
  return spacing === VIM_JOIN_SPACED ? current.trimEnd().length : current.length;
}
function swapCaseChar(char) {
  const upper = char.toUpperCase();
  const lower = char.toLowerCase();
  return char === upper ? lower : upper;
}
function boundedRangeStart(text, range) {
  return Math.max(FIRST_INDEX2, Math.min(range.start, range.end, text.length));
}
function boundedRangeEnd(text, range, from) {
  return Math.max(from, Math.min(text.length, Math.max(range.start, range.end)));
}
function boundedRow(editor, row) {
  return Math.max(FIRST_INDEX2, Math.min(row, Math.max(FIRST_INDEX2, editor.lines.length - LINE_BREAK_LENGTH)));
}

// src/app/workspace/vim-matching-pair-motion.ts
var FIRST_INDEX3 = 0;
var NEXT_INDEX = 1;
var EMPTY_LENGTH = 0;
var LINE_BREAK_TEXT = "\n";
var PAIR_ID_PREFIX = "vim-pair";
var POLICY_BALANCED_BRACKET_PAIR = "balanced-bracket-pair-v1";
var DIRECTION_BACKWARD = "backward";
var DIRECTION_FORWARD = "forward";
var ROLE_CLOSE = "close";
var ROLE_OPEN = "open";
var DELIMITER_PAIRS = Object.freeze([
  Object.freeze({ open: "(", close: ")" }),
  Object.freeze({ open: "[", close: "]" }),
  Object.freeze({ open: "{", close: "}" })
]);
var OPEN_DELIMITERS = delimiterMap(ROLE_OPEN);
var CLOSE_DELIMITERS = delimiterMap(ROLE_CLOSE);
function vimMatchingPairMotionDestination(lines, startRow, startColumn) {
  const candidate = delimiterCandidateAtOrAfterCursor(lines, startRow, startColumn);
  if (candidate == null) {
    return void 0;
  }
  const text = lines.join(LINE_BREAK_TEXT);
  return candidate.role === ROLE_OPEN ? matchingPairForward(text, candidate) : matchingPairBackward(text, candidate);
}
function delimiterCandidateAtOrAfterCursor(lines, startRow, startColumn) {
  const line = lines[startRow] ?? "";
  const lineStart = lineStartTextIndex(lines, startRow);
  for (let column = Math.max(FIRST_INDEX3, startColumn); column < line.length; column += NEXT_INDEX) {
    const pair = pairForOpenDelimiter(line[column]) ?? pairForCloseDelimiter(line[column]);
    if (pair != null) {
      return {
        pair,
        role: pair.open === line[column] ? ROLE_OPEN : ROLE_CLOSE,
        textIndex: lineStart + column
      };
    }
  }
  return void 0;
}
function matchingPairForward(text, candidate) {
  let depth = EMPTY_LENGTH;
  for (let index = candidate.textIndex; index < text.length; index += NEXT_INDEX) {
    if (text[index] === candidate.pair.open) {
      depth += NEXT_INDEX;
    } else if (text[index] === candidate.pair.close) {
      depth -= NEXT_INDEX;
      if (depth === EMPTY_LENGTH) {
        return destination(candidate, candidate.textIndex, index, DIRECTION_FORWARD);
      }
    }
  }
  return void 0;
}
function matchingPairBackward(text, candidate) {
  let depth = EMPTY_LENGTH;
  for (let index = candidate.textIndex; index >= FIRST_INDEX3; index -= NEXT_INDEX) {
    if (text[index] === candidate.pair.close) {
      depth += NEXT_INDEX;
    } else if (text[index] === candidate.pair.open) {
      depth -= NEXT_INDEX;
      if (depth === EMPTY_LENGTH) {
        return destination(candidate, index, candidate.textIndex, DIRECTION_BACKWARD);
      }
    }
  }
  return void 0;
}
function destination(candidate, openIndex, closeIndex, direction) {
  const structuralPair = {
    close: candidate.pair.close,
    closeIndex,
    direction,
    open: candidate.pair.open,
    openIndex,
    originIndex: candidate.textIndex,
    pairId: pairId(candidate.pair, openIndex, closeIndex),
    policy: POLICY_BALANCED_BRACKET_PAIR
  };
  return {
    destination: direction === DIRECTION_FORWARD ? closeIndex : openIndex,
    structuralPair
  };
}
function pairId(pair, openIndex, closeIndex) {
  return `${PAIR_ID_PREFIX}:${openIndex}:${closeIndex}:${pair.open}${pair.close}`;
}
function pairForOpenDelimiter(delimiter) {
  return delimiter == null ? void 0 : OPEN_DELIMITERS.get(delimiter);
}
function pairForCloseDelimiter(delimiter) {
  return delimiter == null ? void 0 : CLOSE_DELIMITERS.get(delimiter);
}
function delimiterMap(role) {
  return new Map(DELIMITER_PAIRS.map((pair) => [
    role === ROLE_OPEN ? pair.open : pair.close,
    pair
  ]));
}

// src/app/workspace/vim-motion-basis-digest.ts
var FIRST_INDEX4 = 0;
var FNV_OFFSET_BASIS = 2166136261;
var FNV_PRIME = 16777619;
var HASH_PAD_TEXT = "0";
var HASH_RADIX = 16;
var HASH_TEXT_WIDTH = 8;
var LINE_BREAK_TEXT2 = "\n";
var BASIS_DIGEST_PREFIX = "vim-basis";
function vimMotionBasisDigest(lines) {
  const text = lines.join(LINE_BREAK_TEXT2);
  return `${BASIS_DIGEST_PREFIX}:${lines.length}:${text.length}:${fnv1a32Hex(text)}`;
}
function fnv1a32Hex(text) {
  let hash = FNV_OFFSET_BASIS;
  for (let index = FIRST_INDEX4; index < text.length; index += 1) {
    hash = Math.imul(hash ^ text.charCodeAt(index), FNV_PRIME);
  }
  return (hash >>> FIRST_INDEX4).toString(HASH_RADIX).padStart(HASH_TEXT_WIDTH, HASH_PAD_TEXT);
}

// src/app/workspace/vim-paragraph-motion.ts
var VimParagraphMotionNames = Object.freeze({
  Backward: "paragraphBackward",
  Forward: "paragraphForward"
});
var InvalidVimParagraphMotionError = class extends Error {
  constructor(motion) {
    super(`Unsupported Vim paragraph motion: ${motion}.`);
    this.name = "InvalidVimParagraphMotionError";
  }
};
var EMPTY_LENGTH2 = 0;
var FIRST_INDEX5 = 0;
var ROW_STEP = 1;
var MOTION_PARAGRAPH_BACKWARD = VimParagraphMotionNames.Backward;
var MOTION_PARAGRAPH_FORWARD = VimParagraphMotionNames.Forward;
function vimParagraphMotionDestination(lines, startRow, startColumn, motion, count) {
  const paragraphMotion = vimParagraphMotionName(motion);
  return lineStartTextIndex(
    lines,
    paragraphDestinationRow(lines, startRow, startColumn, paragraphMotion, count)
  );
}
function paragraphDestinationRow(lines, startRow, startColumn, motion, count) {
  let row = boundedRow2(lines, startRow);
  let column = startColumn;
  for (let step = FIRST_INDEX5; step < count; step += ROW_STEP) {
    if (motion === MOTION_PARAGRAPH_FORWARD) {
      row = nextParagraphStartRow(lines, row);
    } else {
      row = previousParagraphStartRow(lines, row, column);
    }
    column = FIRST_INDEX5;
  }
  return row;
}
function vimParagraphMotionName(motion) {
  if (motion === MOTION_PARAGRAPH_FORWARD || motion === MOTION_PARAGRAPH_BACKWARD) {
    return motion;
  }
  throw new InvalidVimParagraphMotionError(motion);
}
function nextParagraphStartRow(lines, row) {
  let cursor = row;
  if (!isBlankLine(lines[cursor])) {
    cursor = nextBlankLineRow(lines, cursor);
  }
  return nextNonBlankLineRow(lines, cursor);
}
function previousParagraphStartRow(lines, row, column) {
  let cursor = previousParagraphInteriorRow(lines, row);
  if (column === FIRST_INDEX5 && isParagraphStartRow(lines, cursor) && cursor > FIRST_INDEX5) {
    cursor -= ROW_STEP;
  }
  cursor = previousNonBlankLineRow(lines, cursor);
  return currentParagraphStartRow(lines, cursor);
}
function nextBlankLineRow(lines, row) {
  let cursor = Math.min(lines.length, row + ROW_STEP);
  while (cursor < lines.length && !isBlankLine(lines[cursor])) {
    cursor += ROW_STEP;
  }
  return cursor;
}
function nextNonBlankLineRow(lines, row) {
  let cursor = row;
  while (cursor < lines.length && isBlankLine(lines[cursor])) {
    cursor += ROW_STEP;
  }
  return cursor >= lines.length ? lines.length : boundedRow2(lines, cursor);
}
function previousParagraphInteriorRow(lines, row) {
  let cursor = boundedRow2(lines, row);
  while (cursor > FIRST_INDEX5 && isBlankLine(lines[cursor])) {
    cursor -= ROW_STEP;
  }
  return cursor;
}
function previousNonBlankLineRow(lines, row) {
  let cursor = boundedRow2(lines, row);
  while (cursor > FIRST_INDEX5 && isBlankLine(lines[cursor])) {
    cursor -= ROW_STEP;
  }
  return cursor;
}
function currentParagraphStartRow(lines, row) {
  let cursor = boundedRow2(lines, row);
  while (cursor > FIRST_INDEX5 && !isBlankLine(lines[cursor - ROW_STEP])) {
    cursor -= ROW_STEP;
  }
  return cursor;
}
function isParagraphStartRow(lines, row) {
  return row === FIRST_INDEX5 || isBlankLine(lines[row - ROW_STEP]);
}
function boundedRow2(lines, row) {
  return Math.max(
    FIRST_INDEX5,
    Math.min(row, Math.max(FIRST_INDEX5, lines.length - ROW_STEP))
  );
}
function isBlankLine(line) {
  return (line ?? "").trim().length === EMPTY_LENGTH2;
}

// src/app/workspace/vim-search-motion.ts
var DEFAULT_COUNT = 1;
var EMPTY_LENGTH3 = 0;
var FIRST_INDEX6 = 0;
var MISSING_INDEX = -1;
var NEXT_INDEX2 = 1;
var DIRECTION_BACKWARD2 = VimSearchDirections.Backward;
var DIRECTION_FORWARD2 = VimSearchDirections.Forward;
var MOTION_NEXT_SEARCH = "nextSearch";
var MOTION_PREVIOUS_SEARCH = "previousSearch";
var PATTERN_KIND_LITERAL = "literal";
var POLICY_LITERAL_WRAP = "literal-wrap-v1";
var SEARCH_MATCH_ID_PREFIX = "vim-search-match";
function vimSearchMotionDestination(text, cursorIndex3, motion, count, lastSearch) {
  if (lastSearch == null || lastSearch.pattern.length === EMPTY_LENGTH3) {
    return void 0;
  }
  const direction = repeatDirection(motion, lastSearch.direction);
  if (direction == null) {
    return void 0;
  }
  return countedSearchDestination({
    count: Math.max(DEFAULT_COUNT, count),
    cursorIndex: cursorIndex3,
    direction,
    lastSearch,
    matches: literalSearchMatches(text, lastSearch.pattern)
  });
}
function countedSearchDestination(request) {
  if (request.matches.length === EMPTY_LENGTH3) {
    return void 0;
  }
  let cursor = request.cursorIndex;
  let selected;
  for (let step = FIRST_INDEX6; step < request.count; step += NEXT_INDEX2) {
    selected = request.direction === DIRECTION_FORWARD2 ? nextForwardMatch(request.matches, cursor) : nextBackwardMatch(request.matches, cursor);
    if (selected == null) {
      return void 0;
    }
    cursor = selected.start;
  }
  return selected == null ? void 0 : searchDestination(request.lastSearch, request.direction, selected);
}
function searchDestination(lastSearch, direction, match) {
  const patternDigest = vimMotionBasisDigest([lastSearch.pattern]);
  const searchMatch = {
    direction,
    end: match.end,
    matchId: searchMatchId(patternDigest, match),
    matchOrdinal: match.matchOrdinal,
    patternDigest,
    patternKind: PATTERN_KIND_LITERAL,
    policy: POLICY_LITERAL_WRAP,
    ...lastSearch.searchId == null ? {} : { searchId: lastSearch.searchId },
    start: match.start
  };
  return {
    destination: match.start,
    searchMatch
  };
}
function repeatDirection(motion, lastDirection) {
  if (motion === MOTION_NEXT_SEARCH) {
    return lastDirection;
  }
  if (motion === MOTION_PREVIOUS_SEARCH) {
    return oppositeDirection(lastDirection);
  }
  return void 0;
}
function oppositeDirection(direction) {
  return direction === DIRECTION_FORWARD2 ? DIRECTION_BACKWARD2 : DIRECTION_FORWARD2;
}
function literalSearchMatches(text, pattern) {
  const matches = [];
  let fromIndex = FIRST_INDEX6;
  while (fromIndex <= text.length) {
    const start = text.indexOf(pattern, fromIndex);
    if (start === MISSING_INDEX) {
      return matches;
    }
    matches.push({
      end: start + pattern.length,
      matchOrdinal: matches.length + NEXT_INDEX2,
      start
    });
    fromIndex = start + NEXT_INDEX2;
  }
  return matches;
}
function nextForwardMatch(matches, cursorIndex3) {
  return matches.find((match) => match.start > cursorIndex3) ?? matches[FIRST_INDEX6];
}
function nextBackwardMatch(matches, cursorIndex3) {
  for (let index = matches.length - NEXT_INDEX2; index >= FIRST_INDEX6; index -= NEXT_INDEX2) {
    const match = matches[index];
    if (match != null && match.start < cursorIndex3) {
      return match;
    }
  }
  return matches[matches.length - NEXT_INDEX2];
}
function searchMatchId(patternDigest, match) {
  return `${SEARCH_MATCH_ID_PREFIX}:${patternDigest}:${match.start}:${match.end}:${match.matchOrdinal}`;
}

// src/app/workspace/vim-motion-strategy.ts
var VimMotionStrategyKinds = Object.freeze({
  MatchingPair: 1,
  Paragraph: 2,
  Primitive: 3,
  Search: 4,
  Section: 5
});
var VimPrimitiveMotionKinds = Object.freeze({
  CharacterLeft: 1,
  CharacterRight: 2,
  FileBottom: 3,
  FileTop: 4,
  FirstNonWhitespace: 5,
  LineCurrent: 6,
  LineDown: 7,
  LineEnd: 8,
  LineStart: 9,
  LineUp: 10,
  Word: 11
});
var VimMotionRangePolicies = Object.freeze({
  CurrentLine: 1,
  DirectCharwise: 2,
  IncludeLineBreak: 3,
  InclusiveCharwise: 4
});
var VimMotionTargetShapeKinds = Object.freeze({
  Charwise: 1,
  Linewise: 2
});
var InvalidVimMotionStrategyError = class extends Error {
  constructor(motion) {
    super(`Unsupported Vim motion strategy: ${motion}.`);
    this.name = "InvalidVimMotionStrategyError";
  }
};
var MOTION_CHARACTER_LEFT = "charLeft";
var MOTION_CHARACTER_RIGHT = "charRight";
var MOTION_FILE_BOTTOM = "fileBottom";
var MOTION_FILE_TOP = "fileTop";
var MOTION_FIRST_NON_WHITESPACE = "firstNonWhitespace";
var MOTION_LINE_CURRENT = "lineCurrent";
var MOTION_LINE_DOWN = "lineDown";
var MOTION_LINE_END = "lineEnd";
var MOTION_LINE_START = "lineStart";
var MOTION_LINE_UP = "lineUp";
var MOTION_MATCHING_PAIR = "matchingPair";
var MOTION_NEXT_SEARCH2 = "nextSearch";
var MOTION_PARAGRAPH_BACKWARD2 = VimParagraphMotionNames.Backward;
var MOTION_PARAGRAPH_FORWARD2 = VimParagraphMotionNames.Forward;
var MOTION_PREVIOUS_SEARCH2 = "previousSearch";
var MOTION_SECTION_BACKWARD = "sectionBackward";
var MOTION_SECTION_FORWARD = "sectionForward";
var MOTION_SYMBOL_BACKWARD = "symbolBackward";
var MOTION_SYMBOL_FORWARD = "symbolForward";
var MOTION_WORD_BACKWARD = "wordBackward";
var MOTION_WORD_BIG_BACKWARD = "WORDBackward";
var MOTION_WORD_BIG_END = "WORDEnd";
var MOTION_WORD_BIG_FORWARD = "WORDForward";
var MOTION_WORD_END = "wordEnd";
var MOTION_WORD_FORWARD = "wordForward";
var NO_LINE_STEP = 0;
var LINE_DOWN_STEP = 1;
var LINE_UP_STEP = -1;
var KIND_MATCHING_PAIR = VimMotionStrategyKinds.MatchingPair;
var KIND_PARAGRAPH = VimMotionStrategyKinds.Paragraph;
var KIND_PRIMITIVE = VimMotionStrategyKinds.Primitive;
var KIND_SEARCH = VimMotionStrategyKinds.Search;
var KIND_SECTION = VimMotionStrategyKinds.Section;
var RANGE_CURRENT_LINE = VimMotionRangePolicies.CurrentLine;
var RANGE_DIRECT_CHARWISE = VimMotionRangePolicies.DirectCharwise;
var RANGE_INCLUDE_LINE_BREAK = VimMotionRangePolicies.IncludeLineBreak;
var RANGE_INCLUSIVE_CHARWISE = VimMotionRangePolicies.InclusiveCharwise;
var SHAPE_CHARWISE = VimMotionTargetShapeKinds.Charwise;
var SHAPE_LINEWISE = VimMotionTargetShapeKinds.Linewise;
function vimMotionStrategy(motion) {
  return structuralMotionStrategy(motion) ?? searchMotionStrategy(motion) ?? paragraphMotionStrategy(motion) ?? sectionMotionStrategy(motion) ?? primitiveMotionStrategy(motion);
}
function structuralMotionStrategy(motion) {
  return motion === MOTION_MATCHING_PAIR ? {
    kind: KIND_MATCHING_PAIR,
    motion,
    rangePolicy: RANGE_INCLUSIVE_CHARWISE,
    targetShapeKind: SHAPE_CHARWISE
  } : void 0;
}
function searchMotionStrategy(motion) {
  return motion === MOTION_NEXT_SEARCH2 || motion === MOTION_PREVIOUS_SEARCH2 ? {
    kind: KIND_SEARCH,
    motion,
    rangePolicy: RANGE_DIRECT_CHARWISE,
    targetShapeKind: SHAPE_CHARWISE
  } : void 0;
}
function paragraphMotionStrategy(motion) {
  if (motion === MOTION_PARAGRAPH_FORWARD2 || motion === MOTION_PARAGRAPH_BACKWARD2) {
    return {
      kind: KIND_PARAGRAPH,
      motion,
      paragraphMotion: motion,
      rangePolicy: RANGE_DIRECT_CHARWISE,
      targetShapeKind: SHAPE_CHARWISE
    };
  }
  return void 0;
}
function sectionMotionStrategy(motion) {
  return motion === MOTION_SECTION_FORWARD || motion === MOTION_SECTION_BACKWARD ? {
    kind: KIND_SECTION,
    motion,
    rangePolicy: RANGE_DIRECT_CHARWISE,
    targetShapeKind: SHAPE_CHARWISE
  } : void 0;
}
function primitiveMotionStrategy(motion) {
  return filePrimitiveMotionStrategy(motion) ?? characterPrimitiveMotionStrategy(motion) ?? linePrimitiveMotionStrategy(motion) ?? wordPrimitiveMotionStrategy(motion);
}
function filePrimitiveMotionStrategy(motion) {
  if (motion === MOTION_FILE_TOP) {
    return primitiveLinewiseStrategy(motion, VimPrimitiveMotionKinds.FileTop);
  }
  if (motion === MOTION_FILE_BOTTOM) {
    return primitiveLinewiseStrategy(motion, VimPrimitiveMotionKinds.FileBottom);
  }
  return void 0;
}
function characterPrimitiveMotionStrategy(motion) {
  if (motion === MOTION_CHARACTER_LEFT) {
    return primitiveCharwiseStrategy(motion, VimPrimitiveMotionKinds.CharacterLeft);
  }
  if (motion === MOTION_CHARACTER_RIGHT) {
    return primitiveCharwiseStrategy(motion, VimPrimitiveMotionKinds.CharacterRight);
  }
  return void 0;
}
function linePrimitiveMotionStrategy(motion) {
  if (motion === MOTION_LINE_CURRENT) {
    return primitiveStrategy(motion, VimPrimitiveMotionKinds.LineCurrent, SHAPE_LINEWISE, RANGE_CURRENT_LINE);
  }
  if (motion === MOTION_LINE_DOWN) {
    return primitiveLineStepStrategy(motion, VimPrimitiveMotionKinds.LineDown, LINE_DOWN_STEP);
  }
  if (motion === MOTION_LINE_UP) {
    return primitiveLineStepStrategy(motion, VimPrimitiveMotionKinds.LineUp, LINE_UP_STEP);
  }
  return lineBoundaryPrimitiveMotionStrategy(motion);
}
function lineBoundaryPrimitiveMotionStrategy(motion) {
  if (motion === MOTION_LINE_START) {
    return primitiveCharwiseStrategy(motion, VimPrimitiveMotionKinds.LineStart);
  }
  if (motion === MOTION_FIRST_NON_WHITESPACE) {
    return primitiveCharwiseStrategy(motion, VimPrimitiveMotionKinds.FirstNonWhitespace);
  }
  if (motion === MOTION_LINE_END) {
    return primitiveStrategy(motion, VimPrimitiveMotionKinds.LineEnd, SHAPE_CHARWISE, RANGE_INCLUDE_LINE_BREAK);
  }
  return void 0;
}
function wordPrimitiveMotionStrategy(motion) {
  if (isWordPrimitiveMotion(motion)) {
    return primitiveStrategy(motion, VimPrimitiveMotionKinds.Word, SHAPE_CHARWISE, wordRangePolicy(motion));
  }
  throw new InvalidVimMotionStrategyError(motion);
}
function isWordPrimitiveMotion(motion) {
  return motion === MOTION_WORD_BACKWARD || motion === MOTION_WORD_BIG_BACKWARD || motion === MOTION_WORD_BIG_END || motion === MOTION_WORD_BIG_FORWARD || motion === MOTION_WORD_END || motion === MOTION_WORD_FORWARD || motion === MOTION_SYMBOL_BACKWARD || motion === MOTION_SYMBOL_FORWARD;
}
function wordRangePolicy(motion) {
  return motion === MOTION_WORD_END || motion === MOTION_WORD_BIG_END ? RANGE_INCLUDE_LINE_BREAK : RANGE_DIRECT_CHARWISE;
}
function primitiveCharwiseStrategy(motion, primitiveKind) {
  return primitiveStrategy(motion, primitiveKind, SHAPE_CHARWISE, RANGE_DIRECT_CHARWISE);
}
function primitiveLinewiseStrategy(motion, primitiveKind) {
  return primitiveStrategy(motion, primitiveKind, SHAPE_LINEWISE, RANGE_DIRECT_CHARWISE);
}
function primitiveLineStepStrategy(motion, primitiveKind, lineStep) {
  return {
    kind: KIND_PRIMITIVE,
    lineStep,
    motion,
    primitiveKind,
    rangePolicy: RANGE_DIRECT_CHARWISE,
    targetShapeKind: SHAPE_LINEWISE
  };
}
function primitiveStrategy(motion, primitiveKind, targetShapeKind, rangePolicy) {
  return {
    kind: KIND_PRIMITIVE,
    lineStep: NO_LINE_STEP,
    motion,
    primitiveKind,
    rangePolicy,
    targetShapeKind
  };
}

// src/app/workspace/vim-word-motion.ts
var DEFAULT_STEP = 1;
var EMPTY_LENGTH4 = 0;
var FIRST_INDEX7 = 0;
var MOTION_WORD_BACKWARD2 = "wordBackward";
var MOTION_WORD_END2 = "wordEnd";
var MOTION_WORD_FORWARD2 = "wordForward";
var MOTION_WORD_BIG_BACKWARD2 = "WORDBackward";
var MOTION_WORD_BIG_END2 = "WORDEnd";
var MOTION_WORD_BIG_FORWARD2 = "WORDForward";
function vimWordMotionDestination(text, startIndex, motion, count) {
  let index = startIndex;
  for (let step = FIRST_INDEX7; step < count; step += DEFAULT_STEP) {
    const next = nextWordMotionIndex(text, index, motion);
    if (next == null) {
      return void 0;
    }
    index = next;
  }
  return index;
}
function nextWordMotionIndex(text, index, motion) {
  if (motion === MOTION_WORD_FORWARD2) {
    return nextWordStartIndex(text, index, true);
  }
  if (motion === MOTION_WORD_BACKWARD2) {
    return previousWordStartIndex(text, index);
  }
  if (motion === MOTION_WORD_END2) {
    return wordEndIndex(text, index);
  }
  return nextBigWordMotionIndex(text, index, motion);
}
function nextBigWordMotionIndex(text, index, motion) {
  if (motion === MOTION_WORD_BIG_FORWARD2) {
    return nextBigWordStartIndex(text, index);
  }
  if (motion === MOTION_WORD_BIG_BACKWARD2) {
    return previousBigWordStartIndex(text, index);
  }
  if (motion === MOTION_WORD_BIG_END2) {
    return bigWordEndIndex(text, index);
  }
  return void 0;
}
function nextBigWordStartIndex(text, index) {
  if (text.length === EMPTY_LENGTH4) {
    return FIRST_INDEX7;
  }
  let cursor = boundedTextIndex(text, index);
  cursor = isWhitespaceTextChar(text[cursor]) ? skipWhitespaceForward(text, cursor) : skipWhitespaceForward(text, skipNonWhitespaceForward(text, cursor));
  return boundedTextIndex(text, cursor);
}
function previousBigWordStartIndex(text, index) {
  if (text.length === EMPTY_LENGTH4) {
    return FIRST_INDEX7;
  }
  let cursor = boundedTextIndex(text, index);
  if (cursor === FIRST_INDEX7) {
    return FIRST_INDEX7;
  }
  cursor -= DEFAULT_STEP;
  while (cursor > FIRST_INDEX7 && isWhitespaceTextChar(text[cursor])) {
    cursor -= DEFAULT_STEP;
  }
  while (cursor > FIRST_INDEX7 && !isWhitespaceTextChar(text[cursor - DEFAULT_STEP])) {
    cursor -= DEFAULT_STEP;
  }
  return cursor;
}
function bigWordEndIndex(text, index) {
  if (text.length === EMPTY_LENGTH4) {
    return FIRST_INDEX7;
  }
  let cursor = boundedTextIndex(text, index);
  while (cursor < text.length && isWhitespaceTextChar(text[cursor])) {
    cursor += DEFAULT_STEP;
  }
  if (cursor >= text.length) {
    return text.length - DEFAULT_STEP;
  }
  while (cursor < text.length - DEFAULT_STEP && !isWhitespaceTextChar(text[cursor + DEFAULT_STEP])) {
    cursor += DEFAULT_STEP;
  }
  return cursor;
}
function skipWhitespaceForward(text, start) {
  let cursor = start;
  while (cursor < text.length && isWhitespaceTextChar(text[cursor])) {
    cursor += DEFAULT_STEP;
  }
  return cursor;
}
function skipNonWhitespaceForward(text, start) {
  let cursor = start;
  while (cursor < text.length && !isWhitespaceTextChar(text[cursor])) {
    cursor += DEFAULT_STEP;
  }
  return cursor;
}
function boundedTextIndex(text, index) {
  return Math.max(FIRST_INDEX7, Math.min(index, text.length - DEFAULT_STEP));
}
function isWhitespaceTextChar(char) {
  return char == null || /\s/.test(char);
}

// src/app/workspace/vim-motion-resolver.ts
var VimResolvedTargetShapes = Object.freeze({
  Charwise: "charwise",
  Linewise: "linewise"
});
var DEFAULT_COUNT2 = 1;
var EMPTY_LENGTH5 = 0;
var FIRST_INDEX8 = 0;
var LINE_BREAK_LENGTH2 = 1;
var KIND_MATCHING_PAIR2 = VimMotionStrategyKinds.MatchingPair;
var KIND_PARAGRAPH2 = VimMotionStrategyKinds.Paragraph;
var KIND_PRIMITIVE2 = VimMotionStrategyKinds.Primitive;
var KIND_SEARCH2 = VimMotionStrategyKinds.Search;
var KIND_SECTION2 = VimMotionStrategyKinds.Section;
var PRIMITIVE_CHAR_LEFT = VimPrimitiveMotionKinds.CharacterLeft;
var PRIMITIVE_CHAR_RIGHT = VimPrimitiveMotionKinds.CharacterRight;
var PRIMITIVE_FILE_BOTTOM = VimPrimitiveMotionKinds.FileBottom;
var PRIMITIVE_FILE_TOP = VimPrimitiveMotionKinds.FileTop;
var PRIMITIVE_FIRST_NON_WHITESPACE = VimPrimitiveMotionKinds.FirstNonWhitespace;
var PRIMITIVE_LINE_CURRENT = VimPrimitiveMotionKinds.LineCurrent;
var PRIMITIVE_LINE_DOWN = VimPrimitiveMotionKinds.LineDown;
var PRIMITIVE_LINE_END = VimPrimitiveMotionKinds.LineEnd;
var PRIMITIVE_LINE_START = VimPrimitiveMotionKinds.LineStart;
var PRIMITIVE_LINE_UP = VimPrimitiveMotionKinds.LineUp;
var PRIMITIVE_WORD = VimPrimitiveMotionKinds.Word;
var RANGE_CURRENT_LINE2 = VimMotionRangePolicies.CurrentLine;
var RANGE_INCLUDE_LINE_BREAK2 = VimMotionRangePolicies.IncludeLineBreak;
var RANGE_INCLUSIVE_CHARWISE2 = VimMotionRangePolicies.InclusiveCharwise;
var SHAPE_LINEWISE2 = VimMotionTargetShapeKinds.Linewise;
var TARGET_SHAPE_CHARWISE = VimResolvedTargetShapes.Charwise;
var TARGET_SHAPE_LINEWISE = VimResolvedTargetShapes.Linewise;
function resolveVimMotion(request) {
  const editor = request.editor;
  const basisDigest3 = vimMotionBasisDigest(editor.lines);
  if (editor.lines.length === EMPTY_LENGTH5) {
    return obstructedMotion(request.motion, basisDigest3, "empty-buffer");
  }
  const count = normalizedMotionCount(request.count);
  const cursorBefore = editorCursor(editor);
  const strategy = vimMotionStrategy(request.motion);
  const resolved = motionDestination(editor, strategy, count);
  if (resolved == null) {
    return obstructedMotion(strategy.motion, basisDigest3, obstructionForMotion(strategy));
  }
  const target = motionTargetRange(editor, strategy, resolved.destination, count);
  return {
    basisDigest: basisDigest3,
    count,
    cursorAfter: cursorAtTextIndex(editor.lines, resolved.destination),
    cursorBefore,
    motion: strategy.motion,
    ...resolved.searchMatch == null ? {} : { searchMatch: resolved.searchMatch },
    ...resolved.structuralPair == null ? {} : { structuralPair: resolved.structuralPair },
    target,
    targetShape: targetShape(strategy)
  };
}
function cursorAtTextIndex(lines, index) {
  const position = insertPositionAtIndex(lines, index);
  const line = lines[position.row] ?? "";
  return {
    row: position.row,
    column: clampNormalCol(position.col, line)
  };
}
function motionDestination(editor, strategy, count) {
  if (strategy.kind === KIND_MATCHING_PAIR2) {
    return vimMatchingPairMotionDestination(editor.lines, editor.cursorRow, editor.cursorCol);
  }
  if (strategy.kind === KIND_SEARCH2) {
    return vimSearchMotionDestination(editorText(editor), normalTextIndex(editor), strategy.motion, count, editor.lastSearch);
  }
  if (strategy.kind === KIND_PARAGRAPH2) {
    return {
      destination: vimParagraphMotionDestination(
        editor.lines,
        editor.cursorRow,
        editor.cursorCol,
        strategy.paragraphMotion,
        count
      )
    };
  }
  if (strategy.kind === KIND_PRIMITIVE2) {
    return primitiveMotionDestination(editor, strategy, count);
  }
  return void 0;
}
function primitiveMotionDestination(editor, strategy, count) {
  const destination2 = primitiveDestinationIndex(editor, strategy, count);
  return destination2 == null ? void 0 : { destination: destination2 };
}
function primitiveDestinationIndex(editor, strategy, count) {
  return filePrimitiveDestination(editor, strategy, count) ?? characterPrimitiveDestination(editor, strategy, count) ?? linePrimitiveDestination(editor, strategy, count) ?? wordPrimitiveDestination(editor, strategy, count);
}
function filePrimitiveDestination(editor, strategy, count) {
  if (strategy.primitiveKind === PRIMITIVE_FILE_TOP) {
    return lineStartTextIndex(editor.lines, boundedRow3(editor.lines, count - LINE_BREAK_LENGTH2));
  }
  if (strategy.primitiveKind === PRIMITIVE_FILE_BOTTOM) {
    return lineStartTextIndex(editor.lines, fileBottomRow(editor, count));
  }
  return void 0;
}
function characterPrimitiveDestination(editor, strategy, count) {
  if (strategy.primitiveKind === PRIMITIVE_CHAR_LEFT) {
    return Math.max(lineStartTextIndex(editor.lines, editor.cursorRow), normalTextIndex(editor) - count);
  }
  if (strategy.primitiveKind === PRIMITIVE_CHAR_RIGHT) {
    return Math.min(lineEndTextIndex(editor), normalTextIndex(editor) + count);
  }
  return void 0;
}
function linePrimitiveDestination(editor, strategy, count) {
  if (strategy.primitiveKind === PRIMITIVE_LINE_CURRENT) {
    return lineStartTextIndex(editor.lines, editor.cursorRow);
  }
  if (strategy.primitiveKind === PRIMITIVE_LINE_DOWN || strategy.primitiveKind === PRIMITIVE_LINE_UP) {
    return lineMotionDestination(editor, strategy, count);
  }
  return lineBoundaryPrimitiveDestination(editor, strategy);
}
function lineBoundaryPrimitiveDestination(editor, strategy) {
  if (strategy.primitiveKind === PRIMITIVE_LINE_START) {
    return lineStartTextIndex(editor.lines, editor.cursorRow);
  }
  if (strategy.primitiveKind === PRIMITIVE_FIRST_NON_WHITESPACE) {
    return firstNonWhitespaceIndex(editor);
  }
  if (strategy.primitiveKind === PRIMITIVE_LINE_END) {
    return lineEndTextIndex(editor);
  }
  return void 0;
}
function wordPrimitiveDestination(editor, strategy, count) {
  return strategy.primitiveKind === PRIMITIVE_WORD ? vimWordMotionDestination(editorText(editor), normalTextIndex(editor), strategy.motion, count) : void 0;
}
function obstructionForMotion(strategy) {
  return strategy.kind === KIND_SECTION2 ? "unsupported-section-motion" : "unsupported-motion";
}
function lineMotionDestination(editor, strategy, count) {
  const delta = strategy.lineStep * count;
  const row = boundedRow3(editor.lines, editor.cursorRow + delta);
  const line = editor.lines[row] ?? "";
  return lineStartTextIndex(editor.lines, row) + clampNormalCol(editor.cursorCol, line);
}
function motionTargetRange(editor, strategy, destination2, count) {
  if (strategy.rangePolicy === RANGE_CURRENT_LINE2) {
    return currentLineRange(editor, count);
  }
  if (targetShape(strategy) === TARGET_SHAPE_LINEWISE) {
    return linewiseMotionRange(editor, destination2);
  }
  const cursor = normalTextIndex(editor);
  if (strategy.rangePolicy === RANGE_INCLUSIVE_CHARWISE2) {
    return inclusiveCharwiseMotionRange(cursor, destination2);
  }
  return charwiseMotionRange(
    cursor,
    rangeEndForMotion(editor, strategy, destination2)
  );
}
function rangeEndForMotion(editor, strategy, destination2) {
  if (strategy.rangePolicy === RANGE_INCLUDE_LINE_BREAK2) {
    return Math.min(editorText(editor).length, destination2 + LINE_BREAK_LENGTH2);
  }
  return destination2;
}
function currentLineRange(editor, count) {
  const row = boundedRow3(editor.lines, editor.cursorRow);
  const lastRow = boundedRow3(editor.lines, row + count - LINE_BREAK_LENGTH2);
  return rowsRange(editor, row, lastRow);
}
function linewiseMotionRange(editor, destination2) {
  const cursorRow = boundedRow3(editor.lines, editor.cursorRow);
  const destinationRow = cursorAtTextIndex(editor.lines, destination2).row;
  return rowsRange(
    editor,
    Math.min(cursorRow, destinationRow),
    Math.max(cursorRow, destinationRow)
  );
}
function rowsRange(editor, firstRow, lastRow) {
  const row = boundedRow3(editor.lines, firstRow);
  const endRow = boundedRow3(editor.lines, lastRow);
  const start = lineStartTextIndex(editor.lines, row);
  const line = editor.lines[endRow] ?? "";
  const includesBreak = endRow < editor.lines.length - LINE_BREAK_LENGTH2;
  return {
    start,
    end: lineStartTextIndex(editor.lines, endRow) + line.length + (includesBreak ? LINE_BREAK_LENGTH2 : EMPTY_LENGTH5)
  };
}
function charwiseMotionRange(start, end) {
  return start <= end ? { start, end } : { start: end, end: start };
}
function inclusiveCharwiseMotionRange(start, end) {
  return start <= end ? { start, end: end + LINE_BREAK_LENGTH2 } : { start: end, end: start + LINE_BREAK_LENGTH2 };
}
function targetShape(strategy) {
  return strategy.targetShapeKind === SHAPE_LINEWISE2 ? TARGET_SHAPE_LINEWISE : TARGET_SHAPE_CHARWISE;
}
function firstNonWhitespaceIndex(editor) {
  const line = editor.lines[editor.cursorRow] ?? "";
  return lineStartTextIndex(editor.lines, editor.cursorRow) + leadingWhitespace(line).length;
}
function lineEndTextIndex(editor) {
  const line = editor.lines[editor.cursorRow] ?? "";
  return lineStartTextIndex(editor.lines, editor.cursorRow) + Math.max(FIRST_INDEX8, line.length - LINE_BREAK_LENGTH2);
}
function fileBottomRow(editor, count) {
  return count === DEFAULT_COUNT2 ? Math.max(FIRST_INDEX8, editor.lines.length - LINE_BREAK_LENGTH2) : boundedRow3(editor.lines, count - LINE_BREAK_LENGTH2);
}
function boundedRow3(lines, row) {
  return Math.max(FIRST_INDEX8, Math.min(row, Math.max(FIRST_INDEX8, lines.length - LINE_BREAK_LENGTH2)));
}
function editorCursor(editor) {
  return {
    row: editor.cursorRow,
    column: editor.cursorCol
  };
}
function normalizedMotionCount(count) {
  return Math.max(DEFAULT_COUNT2, count ?? DEFAULT_COUNT2);
}
function obstructedMotion(motion, basisDigest3, obstruction) {
  return {
    basisDigest: basisDigest3,
    motion,
    obstruction
  };
}

// src/app/workspace/vim-text-object-resolver.ts
var DEFAULT_COUNT3 = 1;
var FIRST_INDEX9 = 0;
var INNER_OFFSET = 1;
var EMPTY_LENGTH6 = 0;
var SCOPE_AROUND = "around";
var WORD_TARGET = "word";
var WORD_BIG_TARGET = "WORD";
var PARAGRAPH_TARGET = "paragraph";
var TARGET_DOUBLE_QUOTE = "doubleQuote";
var TARGET_SINGLE_QUOTE = "singleQuote";
var TARGET_BACKTICK = "backtick";
var TARGET_PAREN = "paren";
var TARGET_BRACKET = "bracket";
var TARGET_BRACE = "brace";
var TARGET_ANGLE = "angle";
var LINE_BREAK_TEXT3 = "\n";
var ESCAPE_CHARACTER = "\\";
function resolveVimTextObject(request) {
  const basisDigest3 = vimMotionBasisDigest(request.editor.lines);
  const text = editorText(request.editor);
  if (text.length === EMPTY_LENGTH6) {
    return obstructedTextObject(request, basisDigest3, "empty-buffer");
  }
  const count = Math.max(DEFAULT_COUNT3, request.count ?? DEFAULT_COUNT3);
  if (!supportsCount(request.target, count)) {
    return obstructedTextObject(request, basisDigest3, "unsupported-count");
  }
  const range = textObjectRange(request.editor, request.scope, request.target, count);
  if (range == null) {
    return textObjectObstruction(request, basisDigest3);
  }
  return {
    basisDigest: basisDigest3,
    count,
    scope: request.scope,
    target: request.target,
    targetRange: range,
    targetShape: request.target === PARAGRAPH_TARGET ? "linewise" : "charwise"
  };
}
function textObjectRange(editor, scope2, target, count) {
  if (target === WORD_TARGET || target === WORD_BIG_TARGET) {
    return wordObjectRange(editor, scope2, target, count);
  }
  if (target === PARAGRAPH_TARGET) {
    return paragraphRange(editor, scope2, count);
  }
  return delimiterRange(editor, scope2, target);
}
function wordObjectRange(editor, scope2, target, count) {
  const text = editorText(editor);
  const cursor = cursorIndex(editor);
  const at = nearestWordIndex(text, cursor, target);
  if (at == null) {
    return void 0;
  }
  const base = countedWordRange(text, at, target, count);
  return scope2 === SCOPE_AROUND ? aroundWordRange(text, base) : base;
}
function nearestWordIndex(text, cursor, target) {
  if (isWordObjectChar(text[cursor], target)) {
    return cursor;
  }
  for (let index = cursor + INNER_OFFSET; index < text.length; index += 1) {
    if (isWordObjectChar(text[index], target)) {
      return index;
    }
    if (/\n/.test(text[index] ?? "")) {
      return void 0;
    }
  }
  return void 0;
}
function contiguousWordRange(text, index, target) {
  let start = index;
  let end = index + INNER_OFFSET;
  while (start > FIRST_INDEX9 && isWordObjectChar(text[start - INNER_OFFSET], target)) {
    start -= INNER_OFFSET;
  }
  while (end < text.length && isWordObjectChar(text[end], target)) {
    end += INNER_OFFSET;
  }
  return { start, end };
}
function countedWordRange(text, index, target, count) {
  let range = contiguousWordRange(text, index, target);
  for (let step = DEFAULT_COUNT3; step < count; step += INNER_OFFSET) {
    const next = nearestWordIndex(text, range.end, target);
    if (next == null) {
      return range;
    }
    range = {
      start: range.start,
      end: contiguousWordRange(text, next, target).end
    };
  }
  return range;
}
function aroundWordRange(text, base) {
  let end = base.end;
  while (end < text.length && isInlineWhitespace(text[end])) {
    end += INNER_OFFSET;
  }
  if (end > base.end) {
    return { start: base.start, end };
  }
  let start = base.start;
  while (start > FIRST_INDEX9 && isInlineWhitespace(text[start - INNER_OFFSET])) {
    start -= INNER_OFFSET;
  }
  return { start, end: base.end };
}
function delimiterRange(editor, scope2, target) {
  const pair = delimiterPair(target);
  if (pair == null) {
    return void 0;
  }
  const text = editorText(editor);
  const pairRange = enclosingDelimiterRange(text, cursorIndex(editor), pair);
  if (pairRange == null) {
    return void 0;
  }
  return scope2 === SCOPE_AROUND ? pairRange : {
    start: pairRange.start + INNER_OFFSET,
    end: pairRange.end - INNER_OFFSET
  };
}
function enclosingDelimiterRange(text, cursor, pair) {
  return pair.open === pair.close ? enclosingSymmetricDelimiterRange(text, cursor, pair.open) : enclosingPairedDelimiterRange(text, cursor, pair);
}
function enclosingPairedDelimiterRange(text, cursor, pair) {
  const stack = [];
  let best;
  for (let index = FIRST_INDEX9; index < text.length; index += INNER_OFFSET) {
    if (text[index] === pair.open) {
      stack.push(index);
    } else if (text[index] === pair.close) {
      const start = stack.pop();
      if (start != null && delimiterContainsCursor(start, index, cursor)) {
        best = narrowerRange(best, { start, end: index + INNER_OFFSET });
      }
    }
  }
  return best;
}
function enclosingSymmetricDelimiterRange(text, cursor, delimiter) {
  let start;
  for (let index = FIRST_INDEX9; index < text.length; index += INNER_OFFSET) {
    if (text[index] !== delimiter || isEscapedDelimiter(text, index)) {
      continue;
    }
    if (start == null) {
      start = index;
    } else {
      if (delimiterContainsCursor(start, index, cursor)) {
        return { start, end: index + INNER_OFFSET };
      }
      start = void 0;
    }
  }
  return void 0;
}
function isEscapedDelimiter(text, index) {
  let backslashes = EMPTY_LENGTH6;
  for (let cursor = index - INNER_OFFSET; cursor >= FIRST_INDEX9 && text[cursor] === ESCAPE_CHARACTER; cursor -= INNER_OFFSET) {
    backslashes += INNER_OFFSET;
  }
  return backslashes % 2 === INNER_OFFSET;
}
function delimiterContainsCursor(start, end, cursor) {
  return start < cursor + INNER_OFFSET && cursor < end;
}
function paragraphRange(editor, scope2, count) {
  const row = editor.cursorRow;
  let startRow = row;
  let endRow = row + INNER_OFFSET;
  while (startRow > FIRST_INDEX9 && !blankLine(editor.lines[startRow - INNER_OFFSET])) {
    startRow -= INNER_OFFSET;
  }
  while (endRow < editor.lines.length && !blankLine(editor.lines[endRow])) {
    endRow += INNER_OFFSET;
  }
  endRow = countedParagraphEndRow(editor.lines, endRow, count);
  const includeBlank = scope2 === SCOPE_AROUND && endRow < editor.lines.length;
  return {
    start: lineStartTextIndex(editor.lines, startRow),
    end: paragraphEndIndex(editor, {
      endRow,
      includeBlankLine: includeBlank
    })
  };
}
function countedParagraphEndRow(lines, firstEndRow, count) {
  let endRow = firstEndRow;
  for (let step = DEFAULT_COUNT3; step < count; step += INNER_OFFSET) {
    while (endRow < lines.length && blankLine(lines[endRow])) {
      endRow += INNER_OFFSET;
    }
    while (endRow < lines.length && !blankLine(lines[endRow])) {
      endRow += INNER_OFFSET;
    }
  }
  return endRow;
}
function paragraphEndIndex(editor, request) {
  const cappedRow = request.includeBlankLine ? request.endRow + INNER_OFFSET : request.endRow;
  const row = Math.min(cappedRow, editor.lines.length);
  if (row >= editor.lines.length) {
    return editorText(editor).length;
  }
  return lineStartTextIndex(editor.lines, row);
}
function delimiterPair(target) {
  if (target === TARGET_DOUBLE_QUOTE) {
    return { open: '"', close: '"' };
  }
  if (target === TARGET_SINGLE_QUOTE) {
    return { open: "'", close: "'" };
  }
  if (target === TARGET_BACKTICK) {
    return { open: "`", close: "`" };
  }
  return bracketDelimiterPair(target);
}
function bracketDelimiterPair(target) {
  if (target === TARGET_PAREN) {
    return { open: "(", close: ")" };
  }
  if (target === TARGET_BRACKET) {
    return { open: "[", close: "]" };
  }
  if (target === TARGET_BRACE) {
    return { open: "{", close: "}" };
  }
  return target === TARGET_ANGLE ? { open: "<", close: ">" } : void 0;
}
function textObjectObstruction(request, basisDigest3) {
  const obstruction = delimiterPair(request.target) == null && request.target !== WORD_TARGET && request.target !== WORD_BIG_TARGET && request.target !== PARAGRAPH_TARGET ? "unsupported-text-object" : "missing-delimiter";
  return obstructedTextObject(request, basisDigest3, obstruction);
}
function obstructedTextObject(request, basisDigest3, obstruction) {
  return {
    basisDigest: basisDigest3,
    obstruction,
    scope: request.scope,
    target: request.target
  };
}
function narrowerRange(current, next) {
  return current == null || rangeLength(next) < rangeLength(current) ? next : current;
}
function rangeLength(range) {
  return range.end - range.start;
}
function cursorIndex(editor) {
  return lineStartTextIndex(editor.lines, editor.cursorRow) + editor.cursorCol;
}
function isWordObjectChar(char, target) {
  if (target === WORD_BIG_TARGET) {
    return char != null && !/\s/.test(char);
  }
  return classifyWordChar(char) === WordClasses.Word;
}
function isInlineWhitespace(char) {
  return char != null && char !== LINE_BREAK_TEXT3 && /\s/.test(char);
}
function blankLine(line) {
  return line == null || line.trim().length === EMPTY_LENGTH6;
}
function supportsCount(target, count) {
  return count === DEFAULT_COUNT3 || target === WORD_TARGET || target === WORD_BIG_TARGET || target === PARAGRAPH_TARGET;
}

// src/app/workspace/vim-command-executor.ts
var NORMAL_MODE5 = EditorModes.Normal;
var INSERT_MODE5 = EditorModes.Insert;
var RECORD_REPEAT_DEFAULT = true;
var REGISTER_UNNAMED = '"';
var REGISTER_TEXT_EMPTY = "";
var LINE_BREAK_TEXT4 = "\n";
var LINE_BREAK_LENGTH3 = 1;
function applyVimChordSyntaxToEditor(editor, syntax, options = {}) {
  const cleanEditor = clearVimPending(editor);
  if (syntax.kind !== VimChordSyntaxKinds.Complete) {
    return cleanEditor;
  }
  if (syntax.family === VimChordSyntaxFamilies.Motion && syntax.motion != null) {
    return applyResolvedMotion(cleanEditor, syntax.motion, syntax.count);
  }
  if (syntax.family === VimChordSyntaxFamilies.ModeSwitch && syntax.modeSwitch != null) {
    return applyVimModeSwitch(cleanEditor, syntax.modeSwitch);
  }
  if (syntax.family === VimChordSyntaxFamilies.Mark && syntax.mark != null) {
    return applyVimMarkCommand(cleanEditor, syntax.mark, basisDigest(cleanEditor));
  }
  return applyCompleteCommand(cleanEditor, syntax, options);
}
function repeatLastVimEdit(editor) {
  const repeat = editor.lastVimEdit;
  if (repeat == null) {
    return clearVimPending(editor);
  }
  return applyVimChordSyntaxToEditor(editor, parseVimChordSyntax(repeat.keys));
}
function applyCompleteCommand(editor, syntax, options) {
  if (syntax.family === VimChordSyntaxFamilies.OperatorMotion) {
    return applyOperatorMotion(editor, syntax, options);
  }
  if (syntax.family === VimChordSyntaxFamilies.OperatorTextObject) {
    return applyOperatorTextObject(editor, syntax, options);
  }
  if (syntax.family === VimChordSyntaxFamilies.Put && syntax.operator != null) {
    return applyPutOperator(editor, syntax, options);
  }
  return syntax.operator == null ? editor : applyStandaloneOperator(editor, syntax, options);
}
function applyResolvedMotion(editor, motion, count) {
  const resolved = resolveVimMotion({ editor, motion, count });
  if ("obstruction" in resolved) {
    return editor;
  }
  return {
    ...editor,
    cursorRow: resolved.cursorAfter.row,
    cursorCol: resolved.cursorAfter.column
  };
}
function applyOperatorMotion(editor, syntax, options) {
  if (syntax.motion == null || syntax.operator == null) {
    return editor;
  }
  const resolved = resolveVimMotion({
    editor,
    motion: syntax.motion,
    count: syntax.count
  });
  return "obstruction" in resolved ? editor : applyOperatorTarget(editor, syntax, targetFromMotion(resolved), options);
}
function applyOperatorTextObject(editor, syntax, options) {
  if (syntax.operator == null || syntax.textObject == null) {
    return editor;
  }
  const resolved = resolveTextObjectTarget(editor, syntax.textObject, syntax.count);
  return resolved == null ? editor : applyOperatorTarget(editor, syntax, targetFromTextObject(resolved), options);
}
function resolveTextObjectTarget(editor, textObject, count) {
  const resolved = resolveVimTextObject({
    editor,
    count,
    scope: textObject.scope,
    target: textObject.target
  });
  return "obstruction" in resolved ? void 0 : resolved;
}
function applyStandaloneOperator(editor, syntax, options) {
  if (syntax.operator === VimOperatorNames.DeleteToLineEnd) {
    const target = lineEndTarget(editor);
    return withRepeat(
      applyDeleteRange(editor, syntax, target),
      syntax,
      options,
      repeatFactsForTarget(target)
    );
  }
  if (syntax.operator === VimOperatorNames.ChangeToLineEnd) {
    const target = lineEndTarget(editor);
    return withRepeat(
      applyChangeRange(editor, syntax, target),
      syntax,
      options,
      repeatFactsForTarget(target)
    );
  }
  if (syntax.operator === VimOperatorNames.YankLine) {
    return applyYankRange(editor, syntax, currentLineTarget(editor));
  }
  if (syntax.operator === VimOperatorNames.JoinWithSpace || syntax.operator === VimOperatorNames.JoinNoSpace) {
    return withRepeat(
      applyVimJoinCurrentLine(editor, syntax.operator === VimOperatorNames.JoinWithSpace ? "spaced" : "compact"),
      syntax,
      options,
      repeatFactsForBasis(editor)
    );
  }
  if (syntax.operator === VimOperatorNames.DeleteChar) {
    return applyDeleteChar(editor, syntax, options);
  }
  return editor;
}
function applyDeleteChar(editor, syntax, options) {
  const start = cursorIndex2(editor);
  const count = Math.max(1, syntax.count ?? 1);
  const target = {
    basisDigest: basisDigest(editor),
    range: { start, end: start + count },
    shape: VimResolvedTargetShapes.Charwise
  };
  const next = applyDeleteRange(editor, syntax, target);
  return withRepeat(next, syntax, options, repeatFactsForTarget(target));
}
function applyOperatorTarget(editor, syntax, target, options) {
  if (syntax.operator === VimOperatorNames.Delete) {
    return withRepeat(applyDeleteRange(editor, syntax, target), syntax, options, repeatFactsForTarget(target));
  }
  if (syntax.operator === VimOperatorNames.Change) {
    return withRepeat(applyChangeRange(editor, syntax, target), syntax, options, repeatFactsForTarget(target));
  }
  if (syntax.operator === VimOperatorNames.Yank) {
    return applyYankRange(editor, syntax, target);
  }
  if (isVimCaseTransformOperator(syntax.operator)) {
    return withRepeat(
      applyVimCaseTransform(editor, mutationRangeForTarget(editor, target), vimCaseTransformForOperator(syntax.operator)),
      syntax,
      options,
      repeatFactsForTarget(target)
    );
  }
  return editor;
}
function applyDeleteRange(editor, syntax, target) {
  const register = registerFromRange(editor, target, VimOperatorNames.Delete);
  const mutationRange = mutationRangeForTarget(editor, target);
  const next = deleteTextRange(editor, mutationRange.start, mutationRange.end, {
    mode: NORMAL_MODE5,
    register: register.kind
  });
  return withRegisters(next, syntax.register, register);
}
function applyChangeRange(editor, syntax, target) {
  const register = registerFromRange(editor, target, VimOperatorNames.Change);
  const mutationRange = changeMutationRangeForTarget(editor, target);
  const next = deleteTextRange(editor, mutationRange.start, mutationRange.end, {
    mode: INSERT_MODE5,
    register: register.kind
  });
  return withRegisters(next, syntax.register, register);
}
function applyYankRange(editor, syntax, target) {
  const register = registerFromRange(editor, target, VimOperatorNames.Yank);
  const next = yankTextRange(editor, target.range.start, target.range.end, register.kind);
  return withRegisters(next, syntax.register, register);
}
function applyPutOperator(editor, syntax, options) {
  const register = selectedRegister(editor, syntax.register);
  if (register == null) {
    return editor;
  }
  const placement = syntax.operator === VimOperatorNames.PutBefore ? PastePlacements.Before : PastePlacements.After;
  const next = pasteRegister({ ...editor, register }, placement);
  return withRepeat(next, syntax, options, repeatFactsForBasis(editor));
}
function targetFromMotion(resolved) {
  return {
    basisDigest: resolved.basisDigest,
    range: resolved.target,
    shape: resolved.targetShape
  };
}
function targetFromTextObject(resolved) {
  return {
    basisDigest: resolved.basisDigest,
    range: resolved.targetRange,
    shape: resolved.targetShape
  };
}
function currentLineTarget(editor) {
  return {
    basisDigest: basisDigest(editor),
    range: currentLineRange2(editor),
    shape: VimResolvedTargetShapes.Linewise
  };
}
function lineEndTarget(editor) {
  return {
    basisDigest: basisDigest(editor),
    range: {
      start: cursorIndex2(editor),
      end: currentLineEndIndex(editor)
    },
    shape: VimResolvedTargetShapes.Charwise
  };
}
function registerFromRange(editor, target, operation) {
  const kind = registerKind(target.shape);
  return {
    kind,
    text: registerText(editor, target.range, target.shape),
    source: {
      basisDigest: target.basisDigest,
      operation,
      rangeStart: target.range.start,
      rangeEnd: target.range.end
    }
  };
}
function registerText(editor, range, shape) {
  const text = rangeText(editor, range);
  return shape === VimResolvedTargetShapes.Linewise && text.endsWith(LINE_BREAK_TEXT4) ? text.slice(0, -LINE_BREAK_LENGTH3) : text;
}
function withRegisters(editor, name, register) {
  const registers = {
    ...editor.registers ?? {},
    [REGISTER_UNNAMED]: register,
    ...name == null ? {} : { [name]: register }
  };
  return {
    ...editor,
    register,
    registers
  };
}
function selectedRegister(editor, name) {
  return name == null ? editor.register : editor.registers?.[name];
}
function withRepeat(editor, syntax, options, facts) {
  return options.recordRepeat ?? RECORD_REPEAT_DEFAULT ? {
    ...editor,
    lastVimEdit: {
      keys: syntax.keys,
      description: repeatDescription(syntax),
      replayPolicy: "resolve-current-basis",
      ...facts.sourceBasisDigest == null ? {} : { sourceBasisDigest: facts.sourceBasisDigest },
      ...facts.target == null ? {} : { target: facts.target }
    }
  } : editor;
}
function repeatFactsForBasis(editor) {
  return { sourceBasisDigest: basisDigest(editor) };
}
function repeatFactsForTarget(target) {
  return {
    sourceBasisDigest: target.basisDigest,
    target: {
      basisDigest: target.basisDigest,
      rangeEnd: target.range.end,
      rangeStart: target.range.start,
      shape: target.shape
    }
  };
}
function repeatDescription(syntax) {
  return `${syntax.family}:${syntax.operator ?? REGISTER_TEXT_EMPTY}:${syntax.motion ?? REGISTER_TEXT_EMPTY}`;
}
function clearVimPending(editor) {
  return {
    ...editor,
    pendingVimKeys: void 0,
    pendingNormal: void 0
  };
}
function registerKind(shape) {
  return shape === VimResolvedTargetShapes.Linewise ? RegisterKinds.Line : RegisterKinds.Char;
}
function rangeText(editor, range) {
  const text = editorText(editor);
  const start = Math.max(0, Math.min(range.start, range.end));
  const end = Math.max(start, Math.min(text.length, Math.max(range.start, range.end)));
  return text.slice(start, end);
}
function mutationRangeForTarget(editor, target) {
  if (target.shape !== VimResolvedTargetShapes.Linewise) {
    return target.range;
  }
  const text = editorText(editor);
  return target.range.end >= text.length && target.range.start > 0 ? { start: target.range.start - LINE_BREAK_LENGTH3, end: target.range.end } : target.range;
}
function changeMutationRangeForTarget(editor, target) {
  if (target.shape === VimResolvedTargetShapes.Linewise && target.range.end >= editorText(editor).length) {
    return target.range;
  }
  return mutationRangeForTarget(editor, target);
}
function cursorIndex2(editor) {
  return lineStartTextIndex(editor.lines, editor.cursorRow) + editor.cursorCol;
}
function currentLineRange2(editor) {
  const start = lineStartTextIndex(editor.lines, editor.cursorRow);
  const end = start + (editor.lines[editor.cursorRow] ?? REGISTER_TEXT_EMPTY).length;
  return { start, end };
}
function currentLineEndIndex(editor) {
  return lineStartTextIndex(editor.lines, editor.cursorRow) + (editor.lines[editor.cursorRow] ?? REGISTER_TEXT_EMPTY).length;
}
function basisDigest(editor) {
  return vimMotionBasisDigest(editor.lines);
}

// src/app/workspace/editor-editing.ts
var {
  applyPendingOperator: applyPendingOperator2,
  enterNormalMode: enterNormalMode2,
  enterInsertAfterCursor: enterInsertAfterCursor2,
  enterInsertAtLineEnd: enterInsertAtLineEnd2,
  enterInsertAtFirstNonWhitespace: enterInsertAtFirstNonWhitespace2,
  openLineBelow: openLineBelow2,
  openLineAbove: openLineAbove2,
  deleteCharUnderCursor: deleteCharUnderCursor2,
  deleteToLineEnd: deleteToLineEnd2,
  changeToLineEnd: changeToLineEnd2,
  yankCurrentLine: yankCurrentLine2,
  moveCursorLeftInsert: moveCursorLeftInsert2,
  moveCursorRightInsert: moveCursorRightInsert2,
  moveCursorVerticalInsert: moveCursorVerticalInsert2,
  moveCursorLeftNormal: moveCursorLeftNormal2,
  moveCursorRightNormal: moveCursorRightNormal2,
  moveCursorVerticalNormal: moveCursorVerticalNormal2,
  moveCursorToLineStart: moveCursorToLineStart2,
  moveCursorToLineEnd: moveCursorToLineEnd2,
  moveCursorToFirstNonWhitespace: moveCursorToFirstNonWhitespace2,
  moveCursorToTop: moveCursorToTop2,
  moveCursorToBottom: moveCursorToBottom2,
  moveCursorToWordEnd: moveCursorToWordEnd2,
  moveCursorToNextWordStart: moveCursorToNextWordStart2,
  moveCursorToPreviousWordStart: moveCursorToPreviousWordStart2,
  pasteRegister: pasteRegister2,
  backspace: backspace2,
  insertText: insertText2,
  deleteForward: deleteForward2,
  insertNewline: insertNewline2,
  currentLine: currentLine2,
  keyToText: keyToText2,
  clampNormalCol: clampNormalCol2
} = editor_editing_helpers_exports;
var INSERT_MODE6 = EditorModes.Insert;
var INSERT_TAB_TEXT = "  ";
var KEY_DESCRIPTOR_SEPARATOR = "|";
var MODIFIER_ACTIVE = "1";
var MODIFIER_INACTIVE = "0";
var PREVIEW_MIN_SCROLL_ROW = 0;
var PREVIEW_SCROLL_STEP = 1;
var NORMAL_CURSOR_CLAMP_SENTINEL = Number.MAX_SAFE_INTEGER;
var VIM_PENDING_KIND = VimChordSyntaxKinds["Pending"];
var VIM_COMPLETE_KIND = VimChordSyntaxKinds["Complete"];
var PENDING_OPERATOR_BY_TOKEN = /* @__PURE__ */ new Map([
  [PendingNormals.Change, PendingOperators.Change],
  [PendingNormals.Delete, PendingOperators.Delete],
  [PendingNormals.Yank, PendingOperators.Yank]
]);
var NORMAL_COMMANDS = [
  { key: EditorKeys.I, run: (editor) => ({ ...editor, mode: INSERT_MODE6 }) },
  { key: EditorKeys.A, run: (editor) => enterInsertAfterCursor2(editor) },
  { key: EditorKeys.A, shift: true, run: (editor) => enterInsertAtLineEnd2(editor) },
  { key: EditorKeys.I, shift: true, run: (editor) => enterInsertAtFirstNonWhitespace2(editor) },
  { key: EditorKeys.O, run: (editor) => openLineBelow2(editor) },
  { key: EditorKeys.O, shift: true, run: (editor) => openLineAbove2(editor) },
  { key: EditorKeys.P, run: (editor) => pasteRegister2(editor, PastePlacements.After) },
  { key: EditorKeys.P, shift: true, run: (editor) => pasteRegister2(editor, PastePlacements.Before) },
  { key: EditorKeys.X, run: (editor) => deleteCharUnderCursor2(editor) },
  { key: EditorKeys.W, run: (editor) => moveCursorToNextWordStart2(editor) },
  { key: EditorKeys.B, run: (editor) => moveCursorToPreviousWordStart2(editor) },
  { key: EditorKeys.E, run: (editor) => moveCursorToWordEnd2(editor) },
  { key: EditorKeys.FirstNonWhitespace, run: (editor) => moveCursorToFirstNonWhitespace2(editor) },
  { key: EditorKeys.D, run: (editor) => ({ ...editor, pendingNormal: PendingNormals.Delete }) },
  { key: EditorKeys.C, run: (editor) => ({ ...editor, pendingNormal: PendingNormals.Change }) },
  { key: EditorKeys.Y, run: (editor) => ({ ...editor, pendingNormal: PendingNormals.Yank }) },
  { key: EditorKeys.G, run: (editor) => ({ ...editor, pendingNormal: PendingNormals.GoTo }) },
  { key: EditorKeys.G, shift: true, run: (editor) => moveCursorToBottom2(editor) },
  { key: EditorKeys.D, shift: true, run: (editor) => deleteToLineEnd2(editor) },
  { key: EditorKeys.C, shift: true, run: (editor) => changeToLineEnd2(editor) },
  { key: EditorKeys.Y, shift: true, run: (editor) => yankCurrentLine2(editor) },
  { key: EditorKeys.LineStart, run: (editor) => moveCursorToLineStart2(editor) },
  { key: EditorKeys.LineEnd, run: (editor) => moveCursorToLineEnd2(editor) },
  { key: EditorKeys.H, run: (editor) => moveCursorLeftNormal2(editor) },
  { key: EditorKeys.Left, run: (editor) => moveCursorLeftNormal2(editor) },
  { key: EditorKeys.L, run: (editor) => moveCursorRightNormal2(editor) },
  { key: EditorKeys.Right, run: (editor) => moveCursorRightNormal2(editor) },
  { key: EditorKeys.J, run: (editor) => moveCursorVerticalNormal2(editor, 1) },
  { key: EditorKeys.Down, run: (editor) => moveCursorVerticalNormal2(editor, 1) },
  { key: EditorKeys.K, run: (editor) => moveCursorVerticalNormal2(editor, -1) },
  { key: EditorKeys.Up, run: (editor) => moveCursorVerticalNormal2(editor, -1) },
  { key: EditorKeys.PageUp, run: (editor, viewport2) => moveCursorVerticalNormal2(editor, -viewport2.height) },
  { key: EditorKeys.PageDown, run: (editor, viewport2) => moveCursorVerticalNormal2(editor, viewport2.height) },
  { key: EditorKeys.Home, run: (editor) => moveCursorToLineStart2(editor) },
  { key: EditorKeys.End, run: (editor) => moveCursorToLineEnd2(editor) }
];
var NORMAL_COMMAND_MAP = new Map(
  NORMAL_COMMANDS.map((command) => [keyDescriptorId(command), command.run])
);
function ensureEditorVisible(editor, width, height) {
  const normalized = normalizeEditor(editor);
  const line = currentLine2(normalized);
  const safeWidth = Math.max(1, width);
  const safeHeight = Math.max(1, height);
  let scrollRow = normalized.scrollRow;
  let scrollCol = normalized.scrollCol;
  if (normalized.cursorRow < scrollRow) {
    scrollRow = normalized.cursorRow;
  } else if (normalized.cursorRow >= scrollRow + safeHeight) {
    scrollRow = normalized.cursorRow - safeHeight + 1;
  }
  if (normalized.cursorCol < scrollCol) {
    scrollCol = normalized.cursorCol;
  } else if (normalized.cursorCol >= scrollCol + safeWidth) {
    scrollCol = normalized.cursorCol - safeWidth + 1;
  }
  const maxScrollCol = Math.max(0, line.length - safeWidth + 1);
  return {
    ...normalized,
    scrollRow: Math.max(0, scrollRow),
    scrollCol: Math.max(0, Math.min(scrollCol, maxScrollCol))
  };
}
function normalizeEditor(editor) {
  const row = clampIndex(editor.cursorRow, editor.lines.length);
  const line = editor.lines[row] ?? "";
  const maxCol = editor.mode === INSERT_MODE6 ? line.length : clampNormalCol2(NORMAL_CURSOR_CLAMP_SENTINEL, line);
  return {
    ...editor,
    cursorRow: row,
    cursorCol: Math.max(0, Math.min(editor.cursorCol, maxCol))
  };
}
function updateInsertMode(editor, msg, options) {
  const viewport2 = {
    width: Math.max(1, options.viewportWidth),
    height: Math.max(1, options.viewportHeight)
  };
  if (msg.key === EditorKeys.Escape) {
    return ensureEditorVisible(enterNormalMode2(editor), viewport2.width, viewport2.height);
  }
  if (editor.readOnly) {
    return editor;
  }
  const edited = updateInsertNavigation(editor, msg, viewport2) ?? updateInsertMutation(editor, msg, options) ?? updateInsertText(editor, msg);
  if (edited != null) {
    return ensureEditorVisible(edited, viewport2.width, viewport2.height);
  }
  return ensureEditorVisible(editor, viewport2.width, viewport2.height);
}
function updateInsertNavigation(editor, msg, viewport2) {
  if (msg.key === EditorKeys.Left) {
    return moveCursorLeftInsert2(editor);
  }
  if (msg.key === EditorKeys.Right) {
    return moveCursorRightInsert2(editor);
  }
  return updateInsertVerticalNavigation(editor, msg, viewport2);
}
function updateInsertVerticalNavigation(editor, msg, viewport2) {
  if (msg.key === EditorKeys.Up) {
    return moveCursorVerticalInsert2(editor, -1);
  }
  if (msg.key === EditorKeys.Down) {
    return moveCursorVerticalInsert2(editor, 1);
  }
  if (msg.key === EditorKeys.PageUp) {
    return moveCursorVerticalInsert2(editor, -viewport2.height);
  }
  if (msg.key === EditorKeys.PageDown) {
    return moveCursorVerticalInsert2(editor, viewport2.height);
  }
  return updateInsertLineNavigation(editor, msg);
}
function updateInsertLineNavigation(editor, msg) {
  if (msg.key === EditorKeys.Home) {
    return { ...editor, cursorCol: 0 };
  }
  if (msg.key === EditorKeys.End) {
    return { ...editor, cursorCol: currentLine2(editor).length };
  }
  return void 0;
}
function updateInsertMutation(editor, msg, options) {
  if (msg.key === EditorKeys.Backspace) {
    return backspace2(editor);
  }
  if (msg.key === EditorKeys.Delete) {
    return deleteForward2(editor);
  }
  if (msg.key === EditorKeys.Enter) {
    return insertNewline2(editor);
  }
  if (options.allowTabIndent && msg.key === EditorKeys.Tab) {
    return insertText2(editor, INSERT_TAB_TEXT);
  }
  return void 0;
}
function updateInsertText(editor, msg) {
  const inserted = keyToText2(msg);
  return inserted == null ? void 0 : insertText2(editor, inserted);
}
function updateNormalMode(editor, msg, viewportWidth, viewportHeight) {
  const viewport2 = {
    width: Math.max(1, viewportWidth),
    height: Math.max(1, viewportHeight)
  };
  if (msg.key === EditorKeys.Escape) {
    return ensureEditorVisible(clearNormalPending(editor), viewport2.width, viewport2.height);
  }
  if (editor.readOnly) {
    return ensureEditorVisible(editor, viewport2.width, viewport2.height);
  }
  const vimResult = updateVimNormalCommand(editor, msg, viewport2);
  if (vimResult != null) {
    return vimResult;
  }
  const pendingResult = applyPendingNormal(editor, msg, viewport2);
  if (pendingResult != null) {
    return pendingResult;
  }
  const command = NORMAL_COMMAND_MAP.get(keyDescriptorId(msg));
  if (command != null) {
    return ensureEditorVisible(command(editor, viewport2), viewport2.width, viewport2.height);
  }
  return ensureEditorVisible(editor, viewport2.width, viewport2.height);
}
function updateVimNormalCommand(editor, msg, viewport2) {
  if (editor.pendingVimKeys == null && editor.pendingNormal != null) {
    return void 0;
  }
  const key = keyToText2(msg);
  if (key == null) {
    return editor.pendingVimKeys == null ? void 0 : ensureEditorVisible(clearNormalPending(editor), viewport2.width, viewport2.height);
  }
  if (key === VimRepeatKey && editor.pendingVimKeys == null) {
    return ensureEditorVisible(repeatLastVimEdit(editor), viewport2.width, viewport2.height);
  }
  return applyVimSyntaxResult(editor, parseVimChordSyntax(nextVimKeys(editor, key)), viewport2);
}
function applyVimSyntaxResult(editor, syntax, viewport2) {
  if (syntax.kind === VIM_PENDING_KIND) {
    return ensureEditorVisible(pendingVimEditor(editor, syntax), viewport2.width, viewport2.height);
  }
  if (syntax.kind === VIM_COMPLETE_KIND) {
    return ensureEditorVisible(applyVimChordSyntaxToEditor(editor, syntax), viewport2.width, viewport2.height);
  }
  return editor.pendingVimKeys == null ? void 0 : ensureEditorVisible(clearNormalPending(editor), viewport2.width, viewport2.height);
}
function pendingVimEditor(editor, syntax) {
  return {
    ...editor,
    pendingVimKeys: syntax.keys,
    pendingNormal: pendingNormalFromVimSyntax(syntax)
  };
}
function pendingNormalFromVimSyntax(syntax) {
  if (syntax.operator === VimOperatorNames.Delete) {
    return PendingNormals.Delete;
  }
  if (syntax.operator === VimOperatorNames.Change) {
    return PendingNormals.Change;
  }
  if (syntax.operator === VimOperatorNames.Yank) {
    return PendingNormals.Yank;
  }
  return syntax.keys.at(-1) === EditorKeys.G ? PendingNormals.GoTo : void 0;
}
function nextVimKeys(editor, key) {
  return [...editor.pendingVimKeys ?? [], key];
}
function clearNormalPending(editor) {
  return {
    ...editor,
    pendingNormal: void 0,
    pendingVimKeys: void 0
  };
}
function applyPendingNormal(editor, msg, viewport2) {
  const pending = editor.pendingNormal;
  if (pending == null) {
    return void 0;
  }
  const cleared = { ...editor, pendingNormal: void 0 };
  if (pending === PendingNormals.GoTo) {
    if (keyDescriptorId(msg) === keyDescriptorId({ key: EditorKeys.G })) {
      return ensureEditorVisible(moveCursorToTop2(cleared), viewport2.width, viewport2.height);
    }
    return updateNormalMode(cleared, msg, viewport2.width, viewport2.height);
  }
  const operator = PENDING_OPERATOR_BY_TOKEN.get(pending);
  const operated = operator == null ? void 0 : applyPendingOperator2(cleared, operator, msg);
  if (operated != null) {
    return ensureEditorVisible(operated, viewport2.width, viewport2.height);
  }
  return updateNormalMode(cleared, msg, viewport2.width, viewport2.height);
}
function keyDescriptorId(descriptor) {
  return [
    modifierId(descriptor.ctrl),
    modifierId(descriptor.alt),
    modifierId(descriptor.shift),
    descriptor.key
  ].join(KEY_DESCRIPTOR_SEPARATOR);
}
function modifierId(value) {
  return value === true ? MODIFIER_ACTIVE : MODIFIER_INACTIVE;
}
function scrollPreview(editor, msg, height) {
  const maxScrollRow = Math.max(PREVIEW_MIN_SCROLL_ROW, editor.lines.length - PREVIEW_SCROLL_STEP);
  if (msg.key === EditorKeys.Up || msg.key === EditorKeys.K) {
    return { ...editor, scrollRow: Math.max(PREVIEW_MIN_SCROLL_ROW, editor.scrollRow - PREVIEW_SCROLL_STEP) };
  }
  if (msg.key === EditorKeys.Down || msg.key === EditorKeys.J) {
    return { ...editor, scrollRow: Math.min(maxScrollRow, editor.scrollRow + PREVIEW_SCROLL_STEP) };
  }
  if (msg.key === EditorKeys.PageUp) {
    return { ...editor, scrollRow: Math.max(PREVIEW_MIN_SCROLL_ROW, editor.scrollRow - height) };
  }
  if (msg.key === EditorKeys.PageDown) {
    return { ...editor, scrollRow: Math.min(maxScrollRow, editor.scrollRow + height) };
  }
  return editor;
}

// src/app/workspace/workspace-source-highlight.ts
function beginWorkspaceSourceHighlightRefresh(model, viewport2, highlighter) {
  return beginSourceHighlightRefresh(
    model,
    sourceHighlightEditor(model),
    viewport2,
    highlighter,
    workspaceSourceHighlightMessage
  );
}
function sourceHighlightEditor(model) {
  const editor = model.editor;
  if (editor == null || !("bufferId" in model.textAuthority)) {
    return editor;
  }
  const cache = model.textAuthority.cache;
  const latestHeadId = model.textAuthority.lastCausalTransition?.nextHeadId;
  if (cache?.projection == null || cache.bufferId !== model.textAuthority.bufferId || !workspaceTextProjectionMatchesLines(cache.projection, cache.lines) || latestHeadId != null && cache.projection.basisHeadId !== latestHeadId) {
    return { ...editor, requiresProjection: true };
  }
  return {
    ...editor,
    requiresProjection: true,
    projection: cache.projection,
    projectionStartLine: cache.startLine
  };
}

// src/app/workspace/editor-session.ts
function isWorkspaceMarkdownFile(path) {
  return isMarkdownFile(path);
}
function toggleMarkdownPreview(model, sourceHighlighter) {
  if (model.editor == null || !isWorkspaceMarkdownFile(model.editor.path)) {
    return [model, []];
  }
  const next = {
    ...model,
    editor: normalizeEditor(model.editor),
    viewMode: model.viewMode === ViewModes.Source ? ViewModes.Preview : ViewModes.Source
  };
  if (next.viewMode === ViewModes.Source) {
    return beginWorkspaceSourceHighlightRefresh(next, editorViewport(next), sourceHighlighter);
  }
  return [next, []];
}
function beginEditorProjectionRefresh(model, options, ports) {
  const [withGraft, graftCmds] = beginGraftRefresh(model, { force: options.refreshGraft }, ports.graftSession);
  const [withHighlight, highlightCmds] = beginWorkspaceSourceHighlightRefresh(
    withGraft,
    editorViewport(withGraft),
    ports.sourceHighlighter
  );
  return [withHighlight, [...graftCmds, ...highlightCmds]];
}
function beginEditorSourceHighlightRefresh(model, ports) {
  return beginWorkspaceSourceHighlightRefresh(model, editorViewport(model), ports.sourceHighlighter);
}
function beginGraftRefresh(model, options, graftSession) {
  if (model.editor == null) {
    return [clearedGraftRefreshModel(model), []];
  }
  if (shouldReuseGraftInfo(model, options)) {
    return [model, []];
  }
  const requestId = model.graftRequestId + 1;
  const sameFile = model.graftInfo?.path === model.editor.path;
  return [
    {
      ...model,
      graftLoading: true,
      graftRequestId: requestId,
      graftInfo: sameFile ? model.graftInfo : void 0,
      graftSelectedIndex: sameFile ? model.graftSelectedIndex : 0,
      expandedProjectionLaneIndex: sameFile ? model.expandedProjectionLaneIndex : void 0
    },
    [requestGraftInfoCmd(requestId, {
      workspaceRoot: model.workspaceRoot,
      filePath: model.editor.path,
      dirty: model.editor.dirty,
      sourceText: joinLines(model.editor.lines)
    }, graftSession)]
  ];
}
function clearedGraftRefreshModel(model) {
  return {
    ...model,
    graftInfo: void 0,
    graftLoading: false,
    graftSelectedIndex: 0,
    expandedProjectionLaneIndex: void 0
  };
}
function shouldReuseGraftInfo(model, options) {
  return !options.force && model.editor != null && model.graftInfo?.path === model.editor.path && model.graftInfo.dirty === model.editor.dirty && model.graftInfo.projectionSource !== GraftProjectionSources.LiveBuffer;
}
function requestGraftInfoCmd(requestId, request, graftSession) {
  return async () => {
    try {
      return {
        type: WorkspaceMessageTypes.GraftInfo,
        requestId,
        info: await graftSession.loadGraftInfo(request)
      };
    } catch (cause) {
      return {
        type: WorkspaceMessageTypes.GraftInfo,
        requestId,
        info: graftSession.failedGraftInfo({
          ...request,
          message: cause instanceof Error ? cause.message : String(cause)
        })
      };
    }
  };
}

// src/ui/inline-completion-popup-geometry.ts
var INLINE_COMPLETION_POPUP_PLACEMENT = Object.freeze({
  Above: "above",
  Below: "below"
});
var INLINE_COMPLETION_PREVIEW_RULE_WIDTH = 1;
var INLINE_COMPLETION_MIN_WIDTH = 1;
var INLINE_COMPLETION_MIN_HEIGHT = 0;
var INLINE_COMPLETION_ITEM_STEP = 1;
var INLINE_COMPLETION_PREVIEW_WIDTH_RATIO = 0.42;
var INLINE_COMPLETION_PREVIEW_MIN_WIDTH = 24;
var INLINE_COMPLETION_PREVIEW_MAX_WIDTH = 48;
var INLINE_COMPLETION_LIST_MIN_WIDTH_WITH_PREVIEW = 24;
var INLINE_COMPLETION_PREVIEW_HEADER_ROWS = 1;
var INLINE_COMPLETION_PREVIEW_FALLBACK_BODY_ROWS = 1;
function resolveInlineCompletionPopupGeometry(options) {
  const width = resolvedInlineCompletionPopupWidth(options);
  const layout = inlineCompletionPopupLayout(width, options.preview);
  const requestedHeight = inlineCompletionRequestedHeight(options, layout);
  const placement = inlineCompletionPlacement(options.anchor, requestedHeight);
  const availableHeight = inlineCompletionAvailableHeight(options.anchor, placement);
  const height = options.anchor == null ? requestedHeight : Math.min(requestedHeight, availableHeight);
  return {
    x: inlineCompletionPopupX(options.anchor, width),
    y: inlineCompletionPopupY(options.anchor, height, placement),
    width,
    height,
    placement,
    listWidth: layout.listWidth,
    previewWidth: layout.previewWidth,
    previewVisible: layout.previewVisible,
    visibleItemCount: Math.min(options.items.length, height)
  };
}
function inlineCompletionRequestedHeight(options, layout) {
  const listHeight = inlineCompletionListHeight(options);
  const previewHeight = layout.previewVisible && options.preview != null ? previewRowCount(options.preview) : INLINE_COMPLETION_MIN_HEIGHT;
  return Math.max(
    INLINE_COMPLETION_MIN_HEIGHT,
    Math.min(Math.max(listHeight, previewHeight), nonNegativeInteger(options.maxHeight))
  );
}
function inlineCompletionListHeight(options) {
  return Math.min(options.items.length, nonNegativeInteger(options.maxHeight));
}
function previewRowCount(preview) {
  const evidenceRows = preview.evidencePosture == null || preview.evidencePosture.length === 0 ? 0 : 1;
  return INLINE_COMPLETION_PREVIEW_HEADER_ROWS + evidenceRows + Math.max(INLINE_COMPLETION_PREVIEW_FALLBACK_BODY_ROWS, preview.lines.length);
}
function inlineCompletionPopupLayout(width, preview) {
  const previewWidth = resolvedInlineCompletionPreviewWidth(width, preview);
  const previewVisible = previewWidth > 0;
  return {
    listWidth: previewVisible ? width - INLINE_COMPLETION_PREVIEW_RULE_WIDTH - previewWidth : width,
    previewWidth,
    previewVisible
  };
}
function resolvedInlineCompletionPreviewWidth(width, preview) {
  if (preview == null) {
    return 0;
  }
  const desiredPreviewWidth = Math.min(
    INLINE_COMPLETION_PREVIEW_MAX_WIDTH,
    Math.max(
      INLINE_COMPLETION_PREVIEW_MIN_WIDTH,
      Math.floor(width * INLINE_COMPLETION_PREVIEW_WIDTH_RATIO)
    )
  );
  const listWidth = width - INLINE_COMPLETION_PREVIEW_RULE_WIDTH - desiredPreviewWidth;
  return listWidth < INLINE_COMPLETION_LIST_MIN_WIDTH_WITH_PREVIEW ? 0 : desiredPreviewWidth;
}
function resolvedInlineCompletionPopupWidth(options) {
  const requested = positiveInteger(options.width, INLINE_COMPLETION_MIN_WIDTH);
  const screenWidth = options.anchor == null ? requested : positiveInteger(options.anchor.screenWidth, INLINE_COMPLETION_MIN_WIDTH);
  return Math.max(INLINE_COMPLETION_MIN_WIDTH, Math.min(requested, screenWidth));
}
function inlineCompletionPlacement(anchor, height) {
  if (anchor == null) {
    return INLINE_COMPLETION_POPUP_PLACEMENT.Below;
  }
  const below = rowsBelowAnchor(anchor);
  const above = rowsAboveAnchor(anchor);
  return below >= height || below >= above ? INLINE_COMPLETION_POPUP_PLACEMENT.Below : INLINE_COMPLETION_POPUP_PLACEMENT.Above;
}
function inlineCompletionAvailableHeight(anchor, placement) {
  if (anchor == null) {
    return Number.MAX_SAFE_INTEGER;
  }
  return placement === INLINE_COMPLETION_POPUP_PLACEMENT.Below ? rowsBelowAnchor(anchor) : rowsAboveAnchor(anchor);
}
function inlineCompletionPopupX(anchor, width) {
  if (anchor == null) {
    return 0;
  }
  const screenWidth = nonNegativeInteger(anchor.screenWidth);
  const maxX = Math.max(0, screenWidth - width);
  return Math.max(0, Math.min(nonNegativeInteger(anchor.x), maxX));
}
function inlineCompletionPopupY(anchor, height, placement) {
  if (anchor == null) {
    return 0;
  }
  const anchorY = nonNegativeInteger(anchor.y);
  return placement === INLINE_COMPLETION_POPUP_PLACEMENT.Below ? anchorY + INLINE_COMPLETION_ITEM_STEP : Math.max(0, anchorY - height);
}
function rowsBelowAnchor(anchor) {
  return Math.max(
    0,
    nonNegativeInteger(anchor.screenHeight) - nonNegativeInteger(anchor.y) - INLINE_COMPLETION_ITEM_STEP
  );
}
function rowsAboveAnchor(anchor) {
  return Math.max(0, nonNegativeInteger(anchor.y));
}
function positiveInteger(value, minimum) {
  return Number.isFinite(value) ? Math.max(minimum, Math.floor(value)) : minimum;
}
function nonNegativeInteger(value) {
  return positiveInteger(value, 0);
}

// src/ui/inline-completion-popup.ts
var INLINE_COMPLETION_ITEM_KIND = Object.freeze({
  Command: "command",
  File: "file",
  Directory: "directory",
  Symbol: "symbol",
  Documentation: "documentation",
  SourceDefinition: "source_definition",
  CausalHistory: "causal_history"
});
var INLINE_COMPLETION_PREVIEW_KIND = Object.freeze({
  File: "file",
  Documentation: "documentation",
  SourceDefinition: "source_definition",
  CausalHistory: "causal_history",
  Unavailable: "unavailable"
});
var INLINE_COMPLETION_SELECTED_MARK = "\u203A";
var INLINE_COMPLETION_UNSELECTED_MARK = " ";
var INLINE_COMPLETION_COLUMN_GAP = "  ";
var INLINE_COMPLETION_PREVIEW_RULE = "\u2502";
var INLINE_COMPLETION_PREVIEW_EVIDENCE_PREFIX = "Evidence:";
var INLINE_COMPLETION_NO_PREVIEW_TEXT = "No preview";
var INLINE_COMPLETION_KIND_LABELS = {
  [INLINE_COMPLETION_ITEM_KIND.Command]: "cmd",
  [INLINE_COMPLETION_ITEM_KIND.File]: "file",
  [INLINE_COMPLETION_ITEM_KIND.Directory]: "dir",
  [INLINE_COMPLETION_ITEM_KIND.Symbol]: "sym",
  [INLINE_COMPLETION_ITEM_KIND.Documentation]: "docs",
  [INLINE_COMPLETION_ITEM_KIND.SourceDefinition]: "src",
  [INLINE_COMPLETION_ITEM_KIND.CausalHistory]: "hist"
};
var INLINE_COMPLETION_PREVIEW_KIND_LABELS = {
  [INLINE_COMPLETION_PREVIEW_KIND.File]: "FILE",
  [INLINE_COMPLETION_PREVIEW_KIND.Documentation]: "DOCS",
  [INLINE_COMPLETION_PREVIEW_KIND.SourceDefinition]: "SRC",
  [INLINE_COMPLETION_PREVIEW_KIND.CausalHistory]: "HIST",
  [INLINE_COMPLETION_PREVIEW_KIND.Unavailable]: "NONE"
};
var INLINE_COMPLETION_FIRST_INDEX = 0;
var INLINE_COMPLETION_ITEM_STEP2 = 1;
function renderInlineCompletionPopup(options) {
  const geometry = resolveInlineCompletionPopupGeometry(options);
  const surface = createSurface(geometry.width, geometry.height);
  fillSurface(surface, options.theme.surface.drawer);
  const firstItemIndex = firstVisibleCompletionIndex(
    options,
    geometry.visibleItemCount
  );
  for (let row = 0; row < geometry.height; row += INLINE_COMPLETION_ITEM_STEP2) {
    const item = options.items[firstItemIndex + row];
    if (item != null) {
      paintCompletionRow(
        surface,
        {
          item,
          selected: firstItemIndex + row === selectedCompletionIndex(options)
        },
        row,
        geometry.listWidth,
        options.theme
      );
    }
  }
  if (geometry.previewVisible && options.preview != null) {
    paintInlineCompletionPreview(surface, geometry, options.preview, options.theme);
  }
  return surface;
}
function firstVisibleCompletionIndex(options, height) {
  if (height <= 0) {
    return INLINE_COMPLETION_FIRST_INDEX;
  }
  const selected = selectedCompletionIndex(options);
  const overflow = selected - height + INLINE_COMPLETION_ITEM_STEP2;
  return Math.max(
    INLINE_COMPLETION_FIRST_INDEX,
    Math.min(Math.max(0, options.items.length - height), overflow)
  );
}
function selectedCompletionIndex(options) {
  return Math.max(
    INLINE_COMPLETION_FIRST_INDEX,
    Math.min(Math.max(0, options.items.length - 1), options.selectedIndex)
  );
}
function paintCompletionRow(surface, row, y, width, theme) {
  const token = row.selected ? theme.cursor.normal : theme.surface.drawer;
  paintText(surface, completionRowText(row), { x: 0, y, width }, token);
}
function completionRowText(row) {
  const mark = row.selected ? INLINE_COMPLETION_SELECTED_MARK : INLINE_COMPLETION_UNSELECTED_MARK;
  return `${mark} ${row.item.label}${INLINE_COMPLETION_COLUMN_GAP}${kindLabel(row.item.kind)}${INLINE_COMPLETION_COLUMN_GAP}${row.item.detail}`;
}
function kindLabel(kind) {
  return INLINE_COMPLETION_KIND_LABELS[kind];
}
function paintInlineCompletionPreview(surface, geometry, preview, theme) {
  const ruleX = geometry.listWidth;
  const previewX = ruleX + INLINE_COMPLETION_PREVIEW_RULE_WIDTH;
  paintVerticalRule(surface, ruleX, theme.surface.drawer);
  const rows = previewRows(preview);
  for (let y = 0; y < surface.height; y += 1) {
    paintText(
      surface,
      rows[y] ?? "",
      { x: previewX, y, width: geometry.previewWidth },
      theme.surface.drawer
    );
  }
}
function paintVerticalRule(surface, x, token) {
  for (let y = 0; y < surface.height; y += 1) {
    const cell = surface.get(x, y);
    surface.set(x, y, {
      ...cell,
      char: INLINE_COMPLETION_PREVIEW_RULE,
      fg: token.fg,
      fgRGB: token.fgRGB,
      bg: token.bg,
      bgRGB: token.bgRGB,
      modifiers: token.modifiers == null ? void 0 : [...token.modifiers],
      empty: false
    });
  }
}
function previewRows(preview) {
  const rows = [
    `${previewKindLabel(preview.kind)} ${preview.title}`.trim()
  ];
  if (preview.evidencePosture != null && preview.evidencePosture.length > 0) {
    rows.push(
      `${INLINE_COMPLETION_PREVIEW_EVIDENCE_PREFIX} ${preview.evidencePosture}`
    );
  }
  rows.push(
    ...preview.lines.length === 0 ? [INLINE_COMPLETION_NO_PREVIEW_TEXT] : preview.lines
  );
  return rows;
}
function previewKindLabel(kind) {
  return INLINE_COMPLETION_PREVIEW_KIND_LABELS[kind];
}
function paintText(surface, text, bounds, token) {
  if (bounds.width <= 0 || bounds.y < 0 || bounds.y >= surface.height) {
    return;
  }
  const line = stringToSurface(fitLine(text, bounds.width), bounds.width, 1);
  applyToken(line, token);
  surface.blit(line, bounds.x, bounds.y);
}
function fillSurface(surface, token) {
  surface.fill({
    char: " ",
    fg: token.fg,
    fgRGB: token.fgRGB,
    bg: token.bg,
    bgRGB: token.bgRGB,
    empty: false
  });
}
function applyToken(surface, token) {
  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      const cell = surface.get(x, y);
      surface.set(x, y, {
        ...cell,
        fg: token.fg,
        fgRGB: token.fgRGB,
        bg: token.bg,
        bgRGB: token.bgRGB,
        modifiers: token.modifiers == null ? void 0 : [...token.modifiers],
        empty: false
      });
    }
  }
}

// src/app/workspace/jedit-why-observation.ts
var SOURCE_LOCAL_EDITOR_PROVENANCE = "local-editor-provenance";
var SOURCE_LOCAL_TEXT_WINDOW_ENVELOPE = "local-text-window-envelope";
var SOURCE_RECEIPT_REFERENCE = "receipt-reference";
var SOURCE_ECHO_READING_ENVELOPE = "echo-reading-envelope";
var SOURCE_TRANSLATED_EVIDENCE = "translated-evidence";
var SOURCE_NATIVE_EVIDENCE = "native-evidence";
var POSTURE_AVAILABLE = "available";
var POSTURE_MISSING_ENVELOPE = "missing-envelope";
var POSTURE_STALE_BASIS = "stale-basis";
var POSTURE_OBSTRUCTED2 = "obstructed";
var POSTURE_UNAVAILABLE = "unavailable";
var NO_READING_ID = "no-reading";
var NO_BASIS = "no-basis";
var JeditWhyEvidenceSourceKinds = Object.freeze({
  LocalEditorProvenance: SOURCE_LOCAL_EDITOR_PROVENANCE,
  LocalTextWindowEnvelope: SOURCE_LOCAL_TEXT_WINDOW_ENVELOPE,
  ReceiptReference: SOURCE_RECEIPT_REFERENCE,
  EchoReadingEnvelope: SOURCE_ECHO_READING_ENVELOPE,
  TranslatedEvidence: SOURCE_TRANSLATED_EVIDENCE,
  NativeEvidence: SOURCE_NATIVE_EVIDENCE
});
var JeditWhyEvidencePostures = Object.freeze({
  Available: POSTURE_AVAILABLE,
  MissingEnvelope: POSTURE_MISSING_ENVELOPE,
  StaleBasis: POSTURE_STALE_BASIS,
  Obstructed: POSTURE_OBSTRUCTED2,
  Unavailable: POSTURE_UNAVAILABLE
});
function createJeditWhyObservation(input) {
  const cache = readingCache2(input.textAuthority);
  const posture = evidencePosture(input.textAuthority, cache);
  const sources = evidenceSources(input, cache, posture);
  return {
    authority: observationAuthority(input.textAuthority),
    coordinate: observationCoordinate(input, cache),
    evidence: {
      posture,
      sources,
      nativeContinuumWitness: hasNativeContinuumWitness(sources),
      obstruction: observationObstruction(input.textAuthority)
    }
  };
}
function jeditWhyObservationMessage(observation) {
  const basis = observation.coordinate.basisDigest ?? NO_BASIS;
  const reading = observation.coordinate.readingId ?? NO_READING_ID;
  return `observation: ${observation.evidence.posture} ${observation.authority.kind} ${basis} ${reading}`;
}
function observationAuthority(authority) {
  const readingPosture = authorityReadingPosture(authority);
  if (authority.kind === WorkspaceTextAuthorityKinds.Opened) {
    return {
      kind: authority.kind,
      profile: authority.profile,
      filePath: authority.filePath,
      bufferId: authority.bufferId,
      readOnly: authority.readOnly,
      dirty: authority.dirty,
      materialization: authority.materialization,
      hostBasis: authority.hostBasis,
      pendingIntentStatus: authority.pendingIntentStatus,
      readingPosture
    };
  }
  return {
    kind: authority.kind,
    profile: authority.profile,
    filePath: authority.kind === WorkspaceTextAuthorityKinds.None ? void 0 : authority.filePath,
    readingPosture
  };
}
function observationCoordinate(input, cache) {
  return {
    basisDigest: input.basisDigest,
    filePath: authorityFilePath(input.textAuthority),
    bufferId: authorityBufferId(input.textAuthority),
    readingId: cache?.readingId,
    aperture: cache == null ? void 0 : apertureFromCache(cache),
    target: input.target
  };
}
function evidenceSources(input, cache, posture) {
  return [
    evidenceSource(SOURCE_LOCAL_EDITOR_PROVENANCE, POSTURE_AVAILABLE, input.basisDigest),
    ...authorityEvidenceSources(input.textAuthority, cache, posture),
    ...receiptEvidenceSources(input.receiptReferenceId),
    ...extraEvidenceSources(input.extraEvidenceSources)
  ];
}
function authorityEvidenceSources(authority, cache, posture) {
  const readingId = cache?.readingId;
  if (authority.kind !== WorkspaceTextAuthorityKinds.Opened || readingId == null) {
    return [evidenceSource(SOURCE_LOCAL_TEXT_WINDOW_ENVELOPE, posture)];
  }
  return [evidenceSource(SOURCE_LOCAL_TEXT_WINDOW_ENVELOPE, posture, readingId)];
}
function receiptEvidenceSources(receiptId) {
  return receiptId == null ? [] : [evidenceSource(SOURCE_RECEIPT_REFERENCE, POSTURE_AVAILABLE, receiptId)];
}
function evidencePosture(authority, cache) {
  if (currentObstructionIssue(authority) != null) {
    return POSTURE_OBSTRUCTED2;
  }
  if (authority.kind !== WorkspaceTextAuthorityKinds.Opened) {
    return authority.kind === WorkspaceTextAuthorityKinds.Obstructed ? POSTURE_OBSTRUCTED2 : POSTURE_UNAVAILABLE;
  }
  if (cache == null) {
    return POSTURE_MISSING_ENVELOPE;
  }
  return hasUnadmittedIntent(authority) ? POSTURE_STALE_BASIS : POSTURE_AVAILABLE;
}
function authorityReadingPosture(authority) {
  return workspaceTextAuthorityPosture(authority);
}
function readingCache2(authority) {
  return authority.kind === WorkspaceTextAuthorityKinds.Opened ? authority.cache : void 0;
}
function authorityFilePath(authority) {
  return authority.kind === WorkspaceTextAuthorityKinds.None ? void 0 : authority.filePath;
}
function authorityBufferId(authority) {
  return authority.kind === WorkspaceTextAuthorityKinds.Opened ? authority.bufferId : void 0;
}
function apertureFromCache(cache) {
  return {
    coverage: cache.coverage,
    startLine: cache.startLine,
    returnedLineCount: cache.returnedLineCount,
    totalLineCount: cache.totalLineCount,
    hasMoreBefore: cache.hasMoreBefore,
    hasMoreAfter: cache.hasMoreAfter,
    cursorLine: cache.cursorLine,
    viewportLineCount: cache.viewportLineCount,
    truncated: cache.truncated
  };
}
function currentObstructionIssue(authority) {
  return authority.kind === WorkspaceTextAuthorityKinds.Obstructed ? authority.issue : void 0;
}
function hasUnadmittedIntent(authority) {
  if (authority.kind !== WorkspaceTextAuthorityKinds.Opened) {
    return false;
  }
  return authority.pendingIntentStatus === WorkspaceTextIntentStatuses.Predicted || authority.pendingIntentStatus === WorkspaceTextIntentStatuses.Submitted || authority.pendingIntentStatus === WorkspaceTextIntentStatuses.Blocked || authority.pendingIntentStatus === WorkspaceTextIntentStatuses.Obstructed;
}
function observationObstruction(authority) {
  const issue = currentObstructionIssue(authority);
  return issue == null ? void 0 : {
    message: issue.message,
    level: issue.level,
    source: issue.source
  };
}
function evidenceSource(kind, posture, referenceId) {
  return referenceId == null ? { kind, posture } : { kind, posture, referenceId };
}
function extraEvidenceSources(sources) {
  return sources ?? [];
}
function hasNativeContinuumWitness(sources) {
  return sources.some((source) => {
    return source.kind === SOURCE_NATIVE_EVIDENCE && source.posture === POSTURE_AVAILABLE;
  });
}

// src/app/workspace/jedit-command-event-summary.ts
var TARGET_UNAVAILABLE_SUMMARY = "target unavailable";
var KEY_SEQUENCE_EMPTY = "<empty>";
var REVERSES_UNSETTLED_EDIT = "reverses the prior unsettled edit";
var REVERSES_REQUEST_PREFIX = "reverses request";
function commandKeySequence(keys) {
  return keys.length === 0 ? KEY_SEQUENCE_EMPTY : keys.join("");
}
function jeditHistoryCommandEventSummary(command, operator, reversedReceiptId, receipt, reversedRequestId) {
  const reverses = historyReversalSummary(reversedReceiptId, reversedRequestId);
  return `${command} ${operator} ${reverses} receipt ${jeditCommandReceiptMessage(receipt)}`;
}
function historyReversalSummary(reversedReceiptId, reversedRequestId) {
  if (reversedReceiptId != null) {
    return `reverses receipt ${reversedReceiptId}`;
  }
  return reversedRequestId == null ? REVERSES_UNSETTLED_EDIT : `${REVERSES_REQUEST_PREFIX} ${reversedRequestId} awaiting receipt`;
}
function jeditCommandEventSummary(event) {
  const syntax = parseVimChordSyntax(event.keys);
  return syntax.kind === VimChordSyntaxKinds.Complete ? jeditCommandSummary(event.command, syntax, event.target, event.receipt) : event.summary;
}
function jeditCommandSummary(command, syntax, target, receipt) {
  const operation = syntax.operator ?? syntax.family;
  const resolvedTarget = target == null ? TARGET_UNAVAILABLE_SUMMARY : `${target.kind} ${target.rangeStart}..${target.rangeEnd}`;
  return `${command} ${operation} ${resolvedTarget} receipt ${jeditCommandReceiptMessage(receipt)}`;
}
function jeditCommandReceiptMessage(receipt) {
  return receipt.receiptId ?? receipt.posture;
}

// src/app/workspace/jedit-command-event-observation.ts
function jeditCommandEventWithCurrentObservation(event, textAuthority) {
  const withObservation = {
    ...event,
    observation: createJeditWhyObservation({
      basisDigest: event.basisDigest,
      receiptReferenceId: event.receiptId,
      target: event.target,
      textAuthority
    })
  };
  return {
    ...withObservation,
    summary: jeditCommandEventSummary(withObservation)
  };
}
function workspaceTextAuthorityWithCurrentJeditCommandObservation(authority) {
  return authority.lastCommandEvent == null ? authority : workspaceTextAuthorityWithLastCommandEvent(
    authority,
    jeditCommandEventWithCurrentObservation(authority.lastCommandEvent, authority)
  );
}

// src/app/workspace/command-provenance.ts
var JEDIT_WHY_TOAST_TITLE = "Why";
var JEDIT_WHY_NO_EVENT_OBSTRUCTION_CODE = "jedit_why_no_meaningful_event";
var JEDIT_HISTORY_COMMAND_EVENT_FAMILY = "history";
var JeditCommandEventRejectedCodes = Object.freeze({
  InvalidSyntax: "jedit_command_event_invalid_syntax",
  RangeWithoutBasis: "jedit_command_event_range_without_basis"
});
var COMMAND_FIELD_SEPARATOR = " | ";
var RECEIPT_PENDING = "pending";
var RECEIPT_UNAVAILABLE = "unavailable";
var EVENT_ID_SEPARATOR = ":";
var EVENT_KIND_REJECTED = "rejected";
var EVENT_KIND_VIM = "vim";
function explainLastJeditCommand(editor, textAuthority) {
  const result = jeditCommandEventResultFromEditor(editor, textAuthority);
  if (result == null) {
    return noCommandEventReport();
  }
  return result.kind === EVENT_KIND_REJECTED ? rejectedCommandEventReport(result) : commandEventReport(result);
}
function jeditCommandEventFromEditor(editor, textAuthority) {
  const result = jeditCommandEventResultFromEditor(editor, textAuthority);
  return result?.kind === EVENT_KIND_VIM ? result : void 0;
}
function createJeditCommandEvent(input) {
  const syntax = parseVimChordSyntax(input.repeat.keys);
  const command = commandKeySequence(input.repeat.keys);
  if (syntax.kind !== VimChordSyntaxKinds.Complete) {
    return rejectedCommandEvent(command, JeditCommandEventRejectedCodes.InvalidSyntax);
  }
  const receipt = commandReceipt(input.textAuthority);
  const register = registerEffect(input.editor.register);
  const target = commandTarget(input.repeat, syntax);
  if (target != null && target.basisDigest.length === 0) {
    return rejectedCommandEvent(command, JeditCommandEventRejectedCodes.RangeWithoutBasis);
  }
  return eventFromValidatedFacts(input, syntax, receipt, register, target);
}
function createPlannedJeditCommandEvent(input) {
  const result = createJeditCommandEvent(input);
  return result.kind === EVENT_KIND_VIM ? { requestId: input.requestId, event: result } : result;
}
function receivedJeditCommandEventForRequest(textAuthority, requestId, receiptId, reversedReceiptId) {
  const event = plannedOrLastJeditCommandEventForRequest(textAuthority, requestId);
  return event == null ? void 0 : jeditCommandEventWithReceipt(event, { posture: "received", receiptId }, reversedReceiptId);
}
function workspaceTextAuthorityWithAppliedJeditCommandReceipt(authority, requestId, receiptId, reversedReceiptId, evidence = {}) {
  const withReceipt = workspaceTextAuthorityWithReceipt(authority, receiptId, evidence);
  const event = receivedJeditCommandEventForRequest(authority, requestId, receiptId, reversedReceiptId);
  return event == null ? withReceipt : workspaceTextAuthorityWithLastCommandEvent(withReceipt, event);
}
function jeditCommandEventResultFromEditor(editor, textAuthority) {
  const stored = jeditCommandEventFromAuthority(textAuthority);
  if (stored != null) {
    return stored;
  }
  if (editor?.lastVimEdit == null) {
    return void 0;
  }
  return createJeditCommandEvent({
    editor,
    repeat: editor.lastVimEdit,
    textAuthority
  });
}
function jeditCommandEventFromAuthority(textAuthority) {
  return textAuthority.kind === WorkspaceTextAuthorityKinds.Opened ? textAuthority.lastCommandEvent : void 0;
}
function plannedOrLastJeditCommandEventForRequest(textAuthority, requestId) {
  if (textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened) {
    return void 0;
  }
  if (textAuthority.pendingCommandEvent?.requestId === requestId) {
    return textAuthority.pendingCommandEvent.event;
  }
  return textAuthority.lastCommandEvent?.requestId === requestId ? textAuthority.lastCommandEvent : void 0;
}
function eventFromValidatedFacts(input, syntax, receipt, register, target) {
  const command = commandKeySequence(input.repeat.keys);
  const basis = basisDigest2(input.editor, input.repeat, target);
  const observation = createJeditWhyObservation({
    basisDigest: basis,
    receiptReferenceId: receipt.receiptId,
    target,
    textAuthority: input.textAuthority
  });
  return {
    kind: EVENT_KIND_VIM,
    eventId: commandEventId(command, basis, target, receipt, input.requestId),
    command,
    keys: input.repeat.keys,
    family: syntax.family,
    count: syntax.count,
    operator: syntax.operator,
    motion: syntax.motion,
    textObject: syntax.textObject,
    observation,
    basisDigest: basis,
    requestId: input.requestId,
    replayPolicy: input.repeat.replayPolicy,
    receipt,
    receiptId: receipt.receiptId,
    registerEffect: register,
    target,
    result: commandResult(input.editor),
    summary: jeditCommandSummary(command, syntax, target, receipt)
  };
}
function jeditCommandEventWithReceipt(event, receipt, reversedReceiptId) {
  if (event.family === JEDIT_HISTORY_COMMAND_EVENT_FAMILY) {
    const received2 = {
      ...event,
      receipt,
      receiptId: receipt.receiptId,
      reversedReceiptId: reversedReceiptId ?? event.reversedReceiptId
    };
    return {
      ...received2,
      summary: jeditHistoryCommandEventSummary(
        received2.command,
        received2.operator ?? received2.family,
        received2.reversedReceiptId,
        receipt,
        received2.reversedRequestId
      )
    };
  }
  const syntax = parseVimChordSyntax(event.keys);
  const received = {
    ...event,
    eventId: commandEventId(event.command, event.basisDigest, event.target, receipt, event.requestId),
    receipt,
    receiptId: receipt.receiptId
  };
  return {
    ...received,
    summary: syntax.kind === VimChordSyntaxKinds.Complete ? jeditCommandEventSummary(received) : event.summary
  };
}
function commandEventReport(event) {
  return {
    kind: "event",
    title: JEDIT_WHY_TOAST_TITLE,
    event,
    message: commandEventMessage(event)
  };
}
function noCommandEventReport() {
  const message2 = `No meaningful command recorded yet. obstruction: ${JEDIT_WHY_NO_EVENT_OBSTRUCTION_CODE}`;
  return {
    kind: "obstruction",
    title: JEDIT_WHY_TOAST_TITLE,
    code: JEDIT_WHY_NO_EVENT_OBSTRUCTION_CODE,
    message: message2
  };
}
function rejectedCommandEventReport(rejected) {
  return {
    kind: "obstruction",
    title: JEDIT_WHY_TOAST_TITLE,
    code: rejected.code,
    message: rejected.message
  };
}
function commandEventMessage(event) {
  return [
    `command: ${event.command}`,
    `family: ${event.family}`,
    event.operator == null ? void 0 : `operator: ${event.operator}`,
    event.motion == null ? void 0 : `motion: ${event.motion}`,
    textObjectMessage(event.textObject),
    targetMessage(event.target),
    registerEffectMessage(event.registerEffect),
    event.basisDigest == null ? void 0 : `basis: ${event.basisDigest}`,
    jeditWhyObservationMessage(event.observation),
    `receipt: ${jeditCommandReceiptMessage(event.receipt)}`,
    `result: ${event.result.mode} @ ${event.result.cursorRow}:${event.result.cursorCol}`,
    `summary: ${event.summary}`
  ].filter((field) => field != null).join(COMMAND_FIELD_SEPARATOR);
}
function commandTarget(repeat, syntax) {
  if (repeat.target != null) {
    return {
      ...repeat.target,
      kind: targetKind(syntax)
    };
  }
  return void 0;
}
function targetKind(syntax) {
  if (syntax.textObject != null) {
    return "textObject";
  }
  return syntax.motion == null ? "command" : "motion";
}
function textObjectMessage(object) {
  return object == null ? void 0 : `text-object: ${object.scope}:${object.target}`;
}
function targetMessage(target) {
  if (target == null) {
    return void 0;
  }
  return `target: ${target.kind} ${target.shape} ${target.rangeStart}..${target.rangeEnd}`;
}
function registerEffectMessage(effect) {
  if (effect == null) {
    return void 0;
  }
  const range = effect.rangeStart == null || effect.rangeEnd == null ? void 0 : ` ${effect.rangeStart}..${effect.rangeEnd}`;
  const operation = effect.operation == null ? void 0 : ` ${effect.operation}`;
  return `register: ${effect.kind}${operation ?? ""}${range ?? ""}`;
}
function basisDigest2(editor, repeat, target) {
  return repeat.sourceBasisDigest ?? target?.basisDigest ?? editor.register?.source?.basisDigest;
}
function registerEffect(register) {
  if (register == null) {
    return void 0;
  }
  return {
    kind: register.kind,
    basisDigest: register.source?.basisDigest,
    operation: register.source?.operation,
    rangeStart: register.source?.rangeStart,
    rangeEnd: register.source?.rangeEnd
  };
}
function commandReceipt(textAuthority) {
  if (textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened) {
    return { posture: RECEIPT_UNAVAILABLE };
  }
  if (textAuthority.pendingIntentStatus === WorkspaceTextIntentStatuses.Predicted) {
    return { posture: RECEIPT_PENDING };
  }
  return textAuthority.lastReceiptId == null ? { posture: RECEIPT_PENDING } : { posture: "received", receiptId: textAuthority.lastReceiptId };
}
function commandResult(editor) {
  return {
    cursorRow: editor.cursorRow,
    cursorCol: editor.cursorCol,
    mode: editor.mode,
    dirty: editor.dirty
  };
}
function rejectedCommandEvent(command, code) {
  return {
    kind: EVENT_KIND_REJECTED,
    command,
    code,
    message: `Command provenance rejected for ${command}. obstruction: ${code}`
  };
}
function commandEventId(command, basis, target, receipt, requestId) {
  return [
    "jedit-command",
    requestId == null ? "no-request" : `request:${requestId}`,
    command,
    basis ?? "no-basis",
    target?.rangeStart ?? "no-range",
    jeditCommandReceiptMessage(receipt)
  ].join(EVENT_ID_SEPARATOR);
}

// src/app/workspace/workspace-command-names.ts
var WorkspaceCommandNames = Object.freeze({
  Edit: "edit",
  EditAlias: "e",
  Write: "write",
  WriteAlias: "w",
  Quit: "quit",
  QuitAlias: "q",
  QuitBang: "quit!",
  QuitBangAlias: "q!",
  WriteQuit: "wq",
  WriteQuitAlias: "x",
  TimeTravelDebugger: "ttd",
  Strand: "strand",
  Braid: "braid",
  Why: "why",
  Help: "help"
});

// src/app/workspace/workspace-command-catalog.ts
var COMMAND_DETAIL_KEYS = Object.freeze({
  Edit: "footer.command.details.edit",
  Write: "footer.command.details.write",
  Quit: "footer.command.details.quit",
  WriteQuit: "footer.command.details.wq",
  TimeTravelDebugger: "footer.command.details.ttd",
  Strand: "footer.command.details.strand",
  Braid: "footer.command.details.braid",
  Why: "footer.command.details.why",
  Help: "footer.command.details.help"
});
var COMMAND_HELP_TITLE = "Command help";
var UNKNOWN_COMMAND_HELP_PREFIX = "Unknown command:";
var WORKSPACE_COMMAND_DESCRIPTORS = [
  {
    id: "command:edit",
    name: WorkspaceCommandNames.Edit,
    aliases: [WorkspaceCommandNames.EditAlias],
    detail: "Open a file",
    detailKey: COMMAND_DETAIL_KEYS.Edit,
    usage: "edit <path>",
    help: ["Open a workspace file by path or visible file-list name."]
  },
  {
    id: "command:write",
    name: WorkspaceCommandNames.Write,
    aliases: [WorkspaceCommandNames.WriteAlias],
    detail: "Write the current file",
    detailKey: COMMAND_DETAIL_KEYS.Write,
    usage: "write",
    help: ["Materialize the current Echo-backed buffer to disk."],
    requiresOpenFile: true
  },
  {
    id: "command:quit",
    name: WorkspaceCommandNames.Quit,
    aliases: [WorkspaceCommandNames.QuitAlias],
    detail: "Quit jedit",
    detailKey: COMMAND_DETAIL_KEYS.Quit,
    usage: "quit",
    help: ["Open the quit confirmation prompt."]
  },
  {
    id: "command:wq",
    name: WorkspaceCommandNames.WriteQuit,
    aliases: [WorkspaceCommandNames.WriteQuitAlias],
    detail: "Write and quit",
    detailKey: COMMAND_DETAIL_KEYS.WriteQuit,
    usage: "wq",
    help: ["Queue a save, then quit after the save can be trusted."],
    requiresOpenFile: true
  },
  {
    id: "command:ttd",
    name: WorkspaceCommandNames.TimeTravelDebugger,
    aliases: [],
    detail: "Observe a causal tick without moving canonical head",
    detailKey: COMMAND_DETAIL_KEYS.TimeTravelDebugger,
    usage: "ttd <head|here|tick|+n|-n>",
    help: [
      "Unavailable until Echo installs the generated historical-observation operation."
    ]
  },
  {
    id: "command:strand",
    name: WorkspaceCommandNames.Strand,
    aliases: [],
    detail: "Create, switch, or list copy-on-write strands",
    detailKey: COMMAND_DETAIL_KEYS.Strand,
    usage: "strand <list|new [name]|new from here|switch <name>>",
    help: [
      "Unavailable until Echo installs generated strand operations and observations."
    ]
  },
  {
    id: "command:braid",
    name: WorkspaceCommandNames.Braid,
    aliases: [],
    detail: "View, preview, or admit braid candidates",
    detailKey: COMMAND_DETAIL_KEYS.Braid,
    usage: "braid <view|preview [strand]|admit [strand]>",
    help: [
      "Unavailable until Echo installs generated braid operations and observations."
    ]
  },
  {
    id: "command:why",
    name: WorkspaceCommandNames.Why,
    aliases: [],
    detail: "Explain the last meaningful command",
    detailKey: COMMAND_DETAIL_KEYS.Why,
    usage: "why",
    help: [
      "Explain the last meaningful edit or the current range when no command event exists.",
      "The explanation stays anchored near the cursor until Escape or cursor movement."
    ]
  },
  {
    id: "command:help",
    name: WorkspaceCommandNames.Help,
    aliases: [],
    detail: "Show command help",
    detailKey: COMMAND_DETAIL_KEYS.Help,
    usage: "help [command]",
    help: ["Show the command catalog or focused help for one command."]
  }
];
var WORKSPACE_COMMAND_ARGUMENT_DESCRIPTORS = [
  argument({
    id: "ttd:head",
    commandName: WorkspaceCommandNames.TimeTravelDebugger,
    label: "head",
    detail: "Return to canonical head",
    replacementText: "head",
    help: ["Observe the canonical head again."]
  }),
  argument({
    id: "ttd:here",
    commandName: WorkspaceCommandNames.TimeTravelDebugger,
    label: "here",
    detail: "Keep current observer basis",
    replacementText: "here",
    help: ["Leave the current observed basis unchanged."]
  }),
  argument({
    id: "ttd:previous",
    commandName: WorkspaceCommandNames.TimeTravelDebugger,
    label: "-1",
    detail: "Observe previous causal tick",
    replacementText: "-1",
    help: ["Move the observer one causal tick back."]
  }),
  argument({
    id: "strand:list",
    commandName: WorkspaceCommandNames.Strand,
    label: "list",
    detail: "Show worldline graph",
    replacementText: "list",
    help: ["Open the worldline graph drawer."]
  }),
  argument({
    id: "strand:new-here",
    commandName: WorkspaceCommandNames.Strand,
    label: "new from here",
    detail: "Fork from current basis",
    replacementText: "new from here",
    help: ["Create a named strand from the current observer basis."]
  }),
  argument({
    id: "strand:switch-main",
    commandName: WorkspaceCommandNames.Strand,
    label: "switch main",
    detail: "Switch back to main",
    replacementText: "switch main",
    help: ["Switch the active worldline posture back to main."]
  }),
  argument({
    id: "braid:view",
    commandName: WorkspaceCommandNames.Braid,
    label: "view",
    detail: "Show braid/worldline graph",
    replacementText: "view",
    help: ["Open the worldline graph drawer."]
  }),
  argument({
    id: "braid:preview",
    commandName: WorkspaceCommandNames.Braid,
    label: "preview",
    detail: "Preview current strand braid",
    replacementText: "preview",
    help: ["Preview a braid candidate for the current strand."]
  }),
  argument({
    id: "braid:admit",
    commandName: WorkspaceCommandNames.Braid,
    label: "admit",
    detail: "Admit current braid preview",
    replacementText: "admit",
    help: ["Admit the current braid preview when one exists."]
  })
];
function workspaceCommandDescriptors() {
  return WORKSPACE_COMMAND_DESCRIPTORS;
}
function workspaceCommandArgumentDescriptors(commandName) {
  const normalizedCommandName = normalizedWorkspaceCommandLookup(commandName);
  return WORKSPACE_COMMAND_ARGUMENT_DESCRIPTORS.filter(
    (descriptor) => descriptor.commandName === normalizedCommandName
  );
}
function workspaceCommandDescriptorByName(name) {
  const normalizedName = normalizedWorkspaceCommandLookup(name);
  return WORKSPACE_COMMAND_DESCRIPTORS.find(
    (descriptor) => descriptor.name === normalizedName || descriptor.aliases.some((alias) => alias === normalizedName)
  );
}
function workspaceCommandHelpTitle(name) {
  if (name == null) {
    return COMMAND_HELP_TITLE;
  }
  const descriptor = workspaceCommandDescriptorByName(name);
  return descriptor == null ? COMMAND_HELP_TITLE : `:${descriptor.name}`;
}
function workspaceCommandHelpLines(name) {
  const descriptor = name == null ? void 0 : workspaceCommandDescriptorByName(name);
  if (descriptor != null) {
    return [
      `Usage: :${descriptor.usage}`,
      ...descriptor.help
    ];
  }
  if (name != null) {
    return [`${UNKNOWN_COMMAND_HELP_PREFIX} ${name}`];
  }
  return WORKSPACE_COMMAND_DESCRIPTORS.map(
    (command) => `:${command.usage} - ${command.detail}`
  );
}
function normalizedWorkspaceCommandLookup(name) {
  return name.trim().toLowerCase();
}
function argument(definition) {
  return {
    id: `command-arg:${definition.id}`,
    commandName: definition.commandName,
    previewCommandName: definition.previewCommandName,
    label: definition.label,
    detail: definition.detail,
    replacementText: definition.replacementText,
    help: definition.help
  };
}

// src/app/workspace/focus.ts
function focusCycleState(model) {
  return {
    fileDrawerOpen: model.fileDrawerOpen,
    graftDrawerOpen: model.graftDrawerOpen,
    hasEditor: model.editor != null,
    focusPane: model.focusPane
  };
}
function clearPendingNormal(editor) {
  if (editor.pendingNormal == null) {
    return editor;
  }
  return {
    ...editor,
    pendingNormal: void 0
  };
}
function withFocusPane(model, focusPane) {
  if (model.focusPane === focusPane) {
    return model;
  }
  if (model.editor == null || !shouldClearPendingNormalOnPaneChange(model.focusPane, focusPane)) {
    return {
      ...model,
      focusPane
    };
  }
  return {
    ...model,
    focusPane,
    editor: clearPendingNormal(model.editor)
  };
}

// src/ports/text-authority-evidence.ts
var CheckpointKinds = Object.freeze({
  Initial: "INITIAL",
  ManualSave: "MANUAL_SAVE",
  AutoSave: "AUTO_SAVE"
});

// src/ports/editor-file.ts
var LOAD_KIND_FILE = "file";
var LOAD_KIND_MISSING = "missing";
var LOAD_KIND_DIRECTORY = "directory";
var LOAD_KIND_OBSTRUCTED = "obstructed";
var FINGERPRINT_ALGORITHM_SHA256 = "sha256";
var EditorFileLoadKinds = Object.freeze({
  File: LOAD_KIND_FILE,
  Missing: LOAD_KIND_MISSING,
  Directory: LOAD_KIND_DIRECTORY,
  Obstructed: LOAD_KIND_OBSTRUCTED
});
var EditorFileFingerprintAlgorithms = Object.freeze({
  Sha256: FINGERPRINT_ALGORITHM_SHA256
});
function missingEditorFile(filePath) {
  return {
    kind: LOAD_KIND_MISSING,
    filePath
  };
}
function isLoadedEditorFile(result) {
  return result.kind == null || result.kind === LOAD_KIND_FILE;
}
function isMissingEditorFile(result) {
  return result.kind === LOAD_KIND_MISSING;
}
function isDirectoryEditorFile(result) {
  return result.kind === LOAD_KIND_DIRECTORY;
}
function isObstructedEditorFile(result) {
  return result.kind === LOAD_KIND_OBSTRUCTED;
}

// src/ports/editor-file-fingerprint.ts
var UTF8_ENCODER4 = new TextEncoder();
var SHA256_K = new Uint32Array([
  1116352408,
  1899447441,
  3049323471,
  3921009573,
  961987163,
  1508970993,
  2453635748,
  2870763221,
  3624381080,
  310598401,
  607225278,
  1426881987,
  1925078388,
  2162078206,
  2614888103,
  3248222580,
  3835390401,
  4022224774,
  264347078,
  604807628,
  770255983,
  1249150122,
  1555081692,
  1996064986,
  2554220882,
  2821834349,
  2952996808,
  3210313671,
  3336571891,
  3584528711,
  113926993,
  338241895,
  666307205,
  773529912,
  1294757372,
  1396182291,
  1695183700,
  1986661051,
  2177026350,
  2456956037,
  2730485921,
  2820302411,
  3259730800,
  3345764771,
  3516065817,
  3600352804,
  4094571909,
  275423344,
  430227734,
  506948616,
  659060556,
  883997877,
  958139571,
  1322822218,
  1537002063,
  1747873779,
  1955562222,
  2024104815,
  2227730452,
  2361852424,
  2428436474,
  2756734187,
  3204031479,
  3329325298
]);
function rotr32(x, n) {
  return x >>> n | x << 32 - n;
}
function padSha256Input(bytes) {
  const bitLen = bytes.byteLength * 8;
  const paddedLen = Math.ceil((bytes.byteLength + 9) / 64) * 64;
  const padded = new Uint8Array(paddedLen);
  padded.set(bytes);
  padded[bytes.byteLength] = 128;
  const view = new DataView(padded.buffer);
  view.setUint32(paddedLen - 8, Math.floor(bitLen / 4294967296), false);
  view.setUint32(paddedLen - 4, bitLen >>> 0, false);
  return view;
}
function expandMessageSchedule(view, offset, w) {
  for (let i = 0; i < 16; i++) {
    w[i] = view.getUint32(offset + i * 4, false);
  }
  for (let i = 16; i < 64; i++) {
    const s0 = rotr32(w[i - 15], 7) ^ rotr32(w[i - 15], 18) ^ w[i - 15] >>> 3;
    const s1 = rotr32(w[i - 2], 17) ^ rotr32(w[i - 2], 19) ^ w[i - 2] >>> 10;
    w[i] = w[i - 16] + s0 + w[i - 7] + s1 >>> 0;
  }
}
function compressSha256Block(H, w) {
  const s = new Uint32Array(H);
  for (let i = 0; i < 64; i++) {
    const S1 = rotr32(s[4], 6) ^ rotr32(s[4], 11) ^ rotr32(s[4], 25);
    const ch = s[4] & s[5] ^ ~s[4] & s[6];
    const t1 = s[7] + S1 + ch + SHA256_K[i] + w[i] >>> 0;
    const S0 = rotr32(s[0], 2) ^ rotr32(s[0], 13) ^ rotr32(s[0], 22);
    const maj = s[0] & s[1] ^ s[0] & s[2] ^ s[1] & s[2];
    const t2 = S0 + maj >>> 0;
    s[7] = s[6];
    s[6] = s[5];
    s[5] = s[4];
    s[4] = s[3] + t1 >>> 0;
    s[3] = s[2];
    s[2] = s[1];
    s[1] = s[0];
    s[0] = t1 + t2 >>> 0;
  }
  for (let i = 0; i < 8; i++) {
    H[i] = H[i] + s[i] >>> 0;
  }
}
function sha256HexFallback(bytes) {
  const H = new Uint32Array([
    1779033703,
    3144134277,
    1013904242,
    2773480762,
    1359893119,
    2600822924,
    528734635,
    1541459225
  ]);
  const view = padSha256Input(bytes);
  const w = new Uint32Array(64);
  for (let offset = 0; offset < view.byteLength; offset += 64) {
    expandMessageSchedule(view, offset, w);
    compressSha256Block(H, w);
  }
  return Array.from(H, (word) => word.toString(16).padStart(8, "0")).join("");
}
function editorFileFingerprintFromBytes(bytes) {
  let digest;
  if (typeof process !== "undefined" && typeof process.getBuiltinModule === "function") {
    const hash = process.getBuiltinModule("node:crypto").createHash(EditorFileFingerprintAlgorithms.Sha256);
    hash.update(bytes);
    digest = hash.digest("hex");
  } else {
    digest = sha256HexFallback(bytes);
  }
  return {
    algorithm: EditorFileFingerprintAlgorithms.Sha256,
    digest,
    byteLength: bytes.byteLength
  };
}
function editorFileFingerprintFromText(text) {
  return editorFileFingerprintFromBytes(UTF8_ENCODER4.encode(text));
}
function editorFileFingerprintsEqual(left, right) {
  return left.algorithm === right.algorithm && left.digest === right.digest && left.byteLength === right.byteLength;
}

// src/app/workspace/runtime-issue.ts
var RUNTIME_ISSUE_LEVEL_ERROR = "error";
var RUNTIME_ISSUE_LEVEL_WARNING = "warning";
var RUNTIME_ISSUE_SOURCE_COMMAND = "command";
var RUNTIME_ISSUE_SOURCE_EVENTBUS = "eventbus";
var RUNTIME_ISSUE_SOURCE_RUNTIME = "runtime";
var WORKSPACE_RUNTIME_ISSUE_TYPE_SYSTEM = "system";
var WORKSPACE_RUNTIME_ISSUE_NAME_SCENE_LOAD_ERROR = "SceneLoadError";
var RuntimeIssueLevels = Object.freeze({
  Error: RUNTIME_ISSUE_LEVEL_ERROR,
  Warning: RUNTIME_ISSUE_LEVEL_WARNING
});
var RuntimeIssueSources = Object.freeze({
  Command: RUNTIME_ISSUE_SOURCE_COMMAND,
  EventBus: RUNTIME_ISSUE_SOURCE_EVENTBUS,
  Runtime: RUNTIME_ISSUE_SOURCE_RUNTIME
});
var WorkspaceRuntimeIssueTypes = Object.freeze({
  System: WORKSPACE_RUNTIME_ISSUE_TYPE_SYSTEM
});
var WorkspaceRuntimeIssueNames = Object.freeze({
  SceneLoadError: WORKSPACE_RUNTIME_ISSUE_NAME_SCENE_LOAD_ERROR
});

// src/app/workspace/production-text-causal-line-diff.ts
var PRODUCTION_TEXT_CAUSAL_LINE_DIFF_OBSERVED = "causal-line-diff-observed";

// src/app/workspace/production-text-session.ts
var OPEN_OBSTRUCTION_CODE = "text-buffer-open-obstructed";
var EDIT_OBSTRUCTION_CODE = "text-buffer-edit-obstructed";
var QUERY_OBSTRUCTION_CODE = "text-buffer-query-obstructed";
var CHECKPOINT_OBSTRUCTION_CODE = "text-buffer-checkpoint-obstructed";
var MISSING_BUFFER_OBSTRUCTION_CODE = "text-buffer-missing-obstructed";
var TEXT_EXPORT_OBSTRUCTION_CODE = "text-buffer-export-obstructed";
var WHY_RANGE_OBSTRUCTION_CODE = "text-buffer-why-range-obstructed";
var IMPORT_ANCHOR_MISSING_CODE = "text-buffer-import-anchor-missing";
var FILE_CHANGED_SINCE_IMPORT_CODE = "text-buffer-file-changed-since-import";
var FILE_AND_BUFFER_CHANGED_SINCE_IMPORT_CODE = "text-buffer-file-and-buffer-changed-since-import";
var OUTCOME_OPENED = "opened";
var OUTCOME_APPLIED = "applied";
var OUTCOME_CHECKPOINTED = "checkpointed";
var OUTCOME_OBSERVED = "observed";
var OUTCOME_EXPORTED = "exported";
var OUTCOME_RANGE_EXPLAINED = "range-explained";
var OUTCOME_OBSTRUCTED = "obstructed";
var ProductionTextSessionOutcomeKinds = Object.freeze({
  Opened: OUTCOME_OPENED,
  Applied: OUTCOME_APPLIED,
  Checkpointed: OUTCOME_CHECKPOINTED,
  Observed: OUTCOME_OBSERVED,
  CausalLineDiffObserved: PRODUCTION_TEXT_CAUSAL_LINE_DIFF_OBSERVED,
  Exported: OUTCOME_EXPORTED,
  RangeExplained: OUTCOME_RANGE_EXPLAINED,
  Obstructed: OUTCOME_OBSTRUCTED
});
var ProductionTextObstructionCodes = Object.freeze({
  Open: OPEN_OBSTRUCTION_CODE,
  Edit: EDIT_OBSTRUCTION_CODE,
  Query: QUERY_OBSTRUCTION_CODE,
  Checkpoint: CHECKPOINT_OBSTRUCTION_CODE,
  Export: TEXT_EXPORT_OBSTRUCTION_CODE,
  WhyRange: WHY_RANGE_OBSTRUCTION_CODE,
  MissingBuffer: MISSING_BUFFER_OBSTRUCTION_CODE,
  ImportAnchorMissing: IMPORT_ANCHOR_MISSING_CODE,
  FileChangedSinceImport: FILE_CHANGED_SINCE_IMPORT_CODE,
  FileAndBufferChangedSinceImport: FILE_AND_BUFFER_CHANGED_SINCE_IMPORT_CODE
});
var ProductionTextHostBasisKinds = Object.freeze({
  File: "file",
  Missing: "missing"
});
function createProductionTextObstruction(code, atMs, message2) {
  return {
    kind: OUTCOME_OBSTRUCTED,
    obstruction: {
      code,
      issue: {
        level: RuntimeIssueLevels.Error,
        source: RuntimeIssueSources.Command,
        message: message2,
        atMs
      }
    }
  };
}

// src/app/workspace/workspace-text-results.ts
var RESULT_OPENED = "opened";
var RESULT_APPLIED = "applied";
var RESULT_CHECKPOINTED = "checkpointed";
var RESULT_EXPORTED = "exported";
var RESULT_READ = "read";
var RESULT_OBSTRUCTED = "obstructed";
var WorkspaceTextResultKinds = Object.freeze({
  Opened: RESULT_OPENED,
  Applied: RESULT_APPLIED,
  Checkpointed: RESULT_CHECKPOINTED,
  Exported: RESULT_EXPORTED,
  Read: RESULT_READ,
  Obstructed: RESULT_OBSTRUCTED
});

// src/app/workspace/workspace-text-materialization-preflight.ts
var EXPORT_COLLISION_PREFIX = "Text export blocked";
function materializationPreflightIssue(request) {
  const observed = request.editorFile.loadEditorFile(request.filePath);
  return request.hostBasis === WorkspaceTextHostBasisKinds.Missing ? missingHostPreflightIssue(request, observed) : fileHostPreflightIssue(request, observed);
}
function missingHostPreflightIssue(request, observed) {
  return isMissingEditorFile(observed) ? void 0 : observationIssue(request, observed, "appeared on disk after open");
}
function fileHostPreflightIssue(request, observed) {
  if (!isLoadedEditorFile(observed)) {
    return missingOrPathKindIssue(request, observed);
  }
  const current = observed.fingerprint ?? editorFileFingerprintFromText(joinLines(observed.lines));
  return request.hostFingerprint == null || editorFileFingerprintsEqual(request.hostFingerprint, current) ? void 0 : runtimeIssue(`${EXPORT_COLLISION_PREFIX}: ${request.filePath} changed on disk after open`, request.atMs);
}
function missingOrPathKindIssue(request, observed) {
  return isMissingEditorFile(observed) ? runtimeIssue(`${EXPORT_COLLISION_PREFIX}: ${request.filePath} was deleted after open`, request.atMs) : observationIssue(request, observed, "changed host kind after open");
}
function observationIssue(request, observed, fileMessage) {
  if (isLoadedEditorFile(observed)) {
    return runtimeIssue(`${EXPORT_COLLISION_PREFIX}: ${request.filePath} ${fileMessage}`, request.atMs);
  }
  if (isDirectoryEditorFile(observed)) {
    return runtimeIssue(`${EXPORT_COLLISION_PREFIX}: ${request.filePath} is a directory`, request.atMs);
  }
  if (isObstructedEditorFile(observed)) {
    return runtimeIssue(`${EXPORT_COLLISION_PREFIX}: ${request.filePath} could not be read: ${observed.message}`, request.atMs);
  }
  return runtimeIssue(`${EXPORT_COLLISION_PREFIX}: ${request.filePath} was deleted after open`, request.atMs);
}
function runtimeIssue(message2, atMs) {
  return {
    message: message2,
    level: RuntimeIssueLevels.Error,
    source: RuntimeIssueSources.Command,
    atMs
  };
}

// src/app/workspace/workspace-text-open-basis.ts
var OPEN_BASIS_READY = "ready";
var OPEN_BASIS_OBSTRUCTED = "obstructed";
var OPEN_FAILURE_PREFIX = "Text open failed";
var EMPTY_INITIAL_TEXT = "";
var WorkspaceTextOpenBasisResultKinds = Object.freeze({
  Ready: OPEN_BASIS_READY,
  Obstructed: OPEN_BASIS_OBSTRUCTED
});
function workspaceTextOpenBasis(request) {
  const loaded = request.editorFile.loadEditorFile(request.filePath);
  if (isMissingEditorFile(loaded)) {
    return readyOpenBasis({
      initialText: EMPTY_INITIAL_TEXT,
      readOnly: false,
      materialization: WorkspaceMaterializationKinds.Unmaterialized,
      hostBasis: WorkspaceTextHostBasisKinds.Missing
    });
  }
  if (isDirectoryEditorFile(loaded)) {
    return openBasisIssue(request, "is a directory");
  }
  if (isObstructedEditorFile(loaded)) {
    return openBasisIssue(request, loaded.message);
  }
  const initialText = joinLines(loaded.lines);
  return readyOpenBasis({
    initialText,
    readOnly: loaded.readOnly,
    materialization: WorkspaceMaterializationKinds.Materialized,
    hostBasis: WorkspaceTextHostBasisKinds.File,
    hostFingerprint: loaded.fingerprint ?? editorFileFingerprintFromText(initialText)
  });
}
function workspaceTextProductionHostBasis(basis) {
  if (basis.hostBasis === WorkspaceTextHostBasisKinds.Missing) {
    return { kind: ProductionTextHostBasisKinds.Missing };
  }
  return {
    kind: ProductionTextHostBasisKinds.File,
    fingerprint: basis.hostFingerprint ?? editorFileFingerprintFromText(basis.initialText)
  };
}
function openBasisIssue(request, message2) {
  return {
    kind: OPEN_BASIS_OBSTRUCTED,
    issue: runtimeIssue2(`${OPEN_FAILURE_PREFIX}: ${request.filePath}: ${message2}`, request.atMs)
  };
}
function readyOpenBasis(basis) {
  return {
    kind: OPEN_BASIS_READY,
    basis
  };
}
function runtimeIssue2(message2, atMs) {
  return {
    message: message2,
    level: RuntimeIssueLevels.Error,
    source: RuntimeIssueSources.Command,
    atMs
  };
}

// src/app/workspace/workspace-text-open-result.ts
function openedWorkspaceTextResult(request, basis, bufferId, reading, importHeadId) {
  const cache = readingCache(bufferId, reading);
  return {
    kind: WorkspaceTextResultKinds.Opened,
    filePath: request.filePath,
    bufferId,
    readOnly: basis.readOnly,
    materialization: basis.materialization,
    hostBasis: basis.hostBasis,
    hostFingerprint: basis.hostFingerprint,
    importHeadId,
    initialLines: cache.lines,
    cache
  };
}

// src/app/workspace/workspace-causal-line-change-observation.ts
var CAUSAL_LINE_DIFF_MAX_BYTES = 67108864;
var CAUSAL_LINE_DIFF_MAX_LINES = 5e6;
var CAUSAL_LINE_DIFF_MAX_REWRITES = 1e4;
var CAUSAL_LINE_DIFF_MAX_MARKERS = 1e5;
async function observeWorkspaceCausalLineChanges(request, nextHeadId) {
  if (request.changeBasisHeadId == null) {
    return unavailableWorkspaceBufferCausalLineChanges(
      WorkspaceBufferCausalLineChangeUnavailableReasons.BasisUnavailable,
      { nextHeadId }
    );
  }
  let observed;
  try {
    observed = await request.productionTextSession.observeCausalLineDiff({
      bufferId: request.bufferId,
      basisHeadId: request.changeBasisHeadId,
      nextHeadId,
      maxByteCount: CAUSAL_LINE_DIFF_MAX_BYTES,
      maxLineCount: CAUSAL_LINE_DIFF_MAX_LINES,
      maxRewriteCount: CAUSAL_LINE_DIFF_MAX_REWRITES,
      maxMarkerCount: CAUSAL_LINE_DIFF_MAX_MARKERS,
      atMs: request.atMs
    });
  } catch (cause) {
    return obstructedLineChanges(
      request,
      nextHeadId,
      cause instanceof Error ? cause.message : String(cause)
    );
  }
  return observed.kind === ProductionTextSessionOutcomeKinds.Obstructed ? obstructedLineChanges(request, nextHeadId, observed.obstruction.issue.message) : observedLineChanges(request, nextHeadId, observed.reading);
}
function observedLineChanges(request, nextHeadId, reading) {
  if (reading.basisHeadId !== request.changeBasisHeadId || reading.nextHeadId !== nextHeadId) {
    return unavailableWorkspaceBufferCausalLineChanges(
      WorkspaceBufferCausalLineChangeUnavailableReasons.EvidenceMismatch,
      { basisHeadId: request.changeBasisHeadId, nextHeadId }
    );
  }
  return workspaceBufferCausalLineChangesFromReading(reading);
}
function obstructedLineChanges(request, nextHeadId, message2) {
  return unavailableWorkspaceBufferCausalLineChanges(
    WorkspaceBufferCausalLineChangeUnavailableReasons.ObservationObstructed,
    { basisHeadId: request.changeBasisHeadId, nextHeadId, message: message2 }
  );
}

// src/app/workspace/workspace-text-commands.ts
var ISSUE_LEVEL_ERROR = RuntimeIssueLevels.Error;
var ISSUE_SOURCE_COMMAND = RuntimeIssueSources.Command;
var OPEN_FAILURE_PREFIX2 = "Text open failed";
var EDIT_FAILURE_PREFIX = "Text edit failed";
var CHECKPOINT_FAILURE_PREFIX = "Text checkpoint failed";
var EXPORT_FAILURE_PREFIX = "Text export failed";
var READ_FAILURE_PREFIX = "Text read failed";
var EDIT_COMMAND_INSERT = "insert";
var EDIT_COMMAND_REPLACE = "replace";
var EDIT_COMMAND_DELETE = "delete";
var INITIAL_CURSOR_LINE = 0;
var DEFAULT_VIEWPORT_LINE_COUNT = 24;
var DEFAULT_BEFORE_LINES = 0;
var DEFAULT_AFTER_LINES = 0;
var DEFAULT_MAX_BYTES = 1048576;
var WorkspaceTextEditCommandKinds = Object.freeze({
  Insert: EDIT_COMMAND_INSERT,
  Replace: EDIT_COMMAND_REPLACE,
  Delete: EDIT_COMMAND_DELETE
});
function createWorkspaceTextOpenCmd(request) {
  return async () => ({
    type: WorkspaceMessageTypes.TextOpenResult,
    requestId: request.requestId,
    result: await openWorkspaceText(request)
  });
}
function defaultWorkspaceTextAperture() {
  return {
    cursorLine: INITIAL_CURSOR_LINE,
    viewportLineCount: DEFAULT_VIEWPORT_LINE_COUNT,
    beforeLines: DEFAULT_BEFORE_LINES,
    afterLines: DEFAULT_AFTER_LINES,
    maxBytes: DEFAULT_MAX_BYTES
  };
}
function workspaceTextApertureFromEditor(editor, viewportLineCount) {
  return {
    ...defaultWorkspaceTextAperture(),
    cursorLine: Math.max(INITIAL_CURSOR_LINE, editor.scrollRow),
    viewportLineCount: Math.max(1, viewportLineCount)
  };
}
function createWorkspaceTextEditCmd(request) {
  return async () => ({
    type: WorkspaceMessageTypes.TextEditResult,
    requestId: request.requestId,
    result: await editWorkspaceText(request)
  });
}
function createWorkspaceTextCheckpointCmd(request) {
  return async () => ({
    type: WorkspaceMessageTypes.TextCheckpointResult,
    requestId: request.requestId,
    result: await checkpointWorkspaceText(request)
  });
}
function createWorkspaceTextExportCmd(request) {
  return async () => ({
    type: WorkspaceMessageTypes.TextExportResult,
    requestId: request.requestId,
    result: await exportWorkspaceText(request)
  });
}
function createWorkspaceTextReadCmd(request) {
  return async () => ({
    type: WorkspaceMessageTypes.TextReadResult,
    requestId: request.requestId,
    result: await readWorkspaceText(request)
  });
}
async function openWorkspaceText(request) {
  try {
    const basisResult = workspaceTextOpenBasis(request);
    if (basisResult.kind === WorkspaceTextOpenBasisResultKinds.Obstructed) {
      return obstructedOpen(request.filePath, basisResult.issue);
    }
    const basis = basisResult.basis;
    const opened = await openAnchoredBuffer(request, basis);
    if (opened.kind === ProductionTextSessionOutcomeKinds.Obstructed) {
      return obstructedOpen(request.filePath, opened.obstruction.issue);
    }
    const observed = await request.productionTextSession.observeWindow({
      bufferId: opened.bufferId,
      ...opened.textBasis,
      aperture: request.aperture ?? defaultWorkspaceTextAperture(),
      atMs: request.atMs
    });
    if (observed.kind === ProductionTextSessionOutcomeKinds.Obstructed) {
      return obstructedOpen(request.filePath, observed.obstruction.issue);
    }
    return openedWorkspaceTextResult(request, basis, opened.bufferId, observed.observed.value, opened.importAnchor.headId);
  } catch (cause) {
    return obstructedOpen(
      request.filePath,
      runtimeIssue3(`${OPEN_FAILURE_PREFIX2}: ${cause instanceof Error ? cause.message : String(cause)}`, request.atMs)
    );
  }
}
function openAnchoredBuffer(request, basis) {
  return request.productionTextSession.openBuffer({
    bufferKey: request.filePath,
    initialText: basis.initialText,
    projectionPath: request.filePath,
    hostBasis: workspaceTextProductionHostBasis(basis),
    atMs: request.atMs
  });
}
async function editWorkspaceText(request) {
  try {
    const edited = await applyWorkspaceTextEdit(request);
    if (edited.kind === ProductionTextSessionOutcomeKinds.Obstructed) {
      return obstructedEdit(request.filePath, edited.obstruction.issue);
    }
    const observed = await request.productionTextSession.observeWindow({
      bufferId: request.bufferId,
      ...edited.result.textBasis,
      aperture: request.aperture,
      atMs: request.atMs
    });
    if (observed.kind === ProductionTextSessionOutcomeKinds.Obstructed) {
      return obstructedEdit(request.filePath, observed.obstruction.issue);
    }
    const cache = readingCache(request.bufferId, observed.observed.value);
    const lineChanges = await observeWorkspaceCausalLineChanges(
      request,
      edited.result.textBasis.basisHeadId
    );
    return {
      kind: WorkspaceTextResultKinds.Applied,
      filePath: request.filePath,
      bufferId: request.bufferId,
      receiptId: edited.result.receiptId,
      causalTransition: edited.result.causalTransition,
      lineChanges,
      cache,
      cursorAfter: request.cursorAfter
    };
  } catch (cause) {
    return obstructedEdit(
      request.filePath,
      runtimeIssue3(`${EDIT_FAILURE_PREFIX}: ${cause instanceof Error ? cause.message : String(cause)}`, request.atMs)
    );
  }
}
function applyWorkspaceTextEdit(request) {
  if (request.kind === EDIT_COMMAND_INSERT) {
    return request.productionTextSession.insertText({
      bufferId: request.bufferId,
      startByte: request.startByte,
      insertText: request.insertText,
      atMs: request.atMs
    });
  }
  if (request.kind === EDIT_COMMAND_REPLACE) {
    return request.productionTextSession.replaceRange({
      bufferId: request.bufferId,
      startByte: request.startByte,
      endByte: request.endByte,
      insertText: request.insertText,
      atMs: request.atMs
    });
  }
  return request.productionTextSession.deleteRange({
    bufferId: request.bufferId,
    startByte: request.startByte,
    endByte: request.endByte,
    atMs: request.atMs
  });
}
async function checkpointWorkspaceText(request) {
  try {
    const checkpointed = await request.productionTextSession.checkpointBuffer({
      bufferId: request.bufferId,
      basisHeadId: request.basisHeadId,
      checkpointKind: CheckpointKinds.ManualSave,
      atMs: request.atMs
    });
    if (checkpointed.kind === ProductionTextSessionOutcomeKinds.Obstructed) {
      return obstructedCheckpoint(request.filePath, checkpointed.obstruction.issue);
    }
    return {
      kind: WorkspaceTextResultKinds.Checkpointed,
      filePath: request.filePath,
      bufferId: request.bufferId,
      checkpointId: checkpointed.result.checkpointId,
      basisHeadId: checkpointed.result.textBasis.basisHeadId
    };
  } catch (cause) {
    return obstructedCheckpoint(
      request.filePath,
      runtimeIssue3(`${CHECKPOINT_FAILURE_PREFIX}: ${cause instanceof Error ? cause.message : String(cause)}`, request.atMs)
    );
  }
}
async function exportWorkspaceText(request) {
  try {
    const exported = await request.productionTextSession.exportSnapshot({
      bufferId: request.bufferId,
      basisHeadId: request.basisHeadId,
      byteRange: request.byteRange,
      atMs: request.atMs
    });
    if (exported.kind === ProductionTextSessionOutcomeKinds.Obstructed) {
      return obstructedExport(request.filePath, exported.obstruction.issue);
    }
    const preflightIssue = materializationPreflightIssue(request);
    if (preflightIssue != null) {
      return obstructedExport(request.filePath, preflightIssue);
    }
    const savedLines = normalizeLines(exported.text);
    request.editorFile.saveEditorFile(request.filePath, savedLines);
    return {
      kind: WorkspaceTextResultKinds.Exported,
      filePath: request.filePath,
      bufferId: request.bufferId,
      readingId: exported.readingId,
      basisHeadId: exported.basisHeadId,
      hostFingerprint: editorFileFingerprintFromText(joinLines(savedLines))
    };
  } catch (cause) {
    return obstructedExport(
      request.filePath,
      runtimeIssue3(`${EXPORT_FAILURE_PREFIX}: ${cause instanceof Error ? cause.message : String(cause)}`, request.atMs)
    );
  }
}
async function readWorkspaceText(request) {
  try {
    const observed = await request.productionTextSession.observeWindow({
      bufferId: request.bufferId,
      basisHeadId: request.basisHeadId,
      byteRange: request.byteRange,
      aperture: request.aperture,
      atMs: request.atMs
    });
    if (observed.kind === ProductionTextSessionOutcomeKinds.Obstructed) {
      return obstructedRead(request.filePath, observed.obstruction.issue);
    }
    return {
      kind: WorkspaceTextResultKinds.Read,
      filePath: request.filePath,
      bufferId: request.bufferId,
      cache: readingCache(request.bufferId, observed.observed.value)
    };
  } catch (cause) {
    return obstructedRead(
      request.filePath,
      runtimeIssue3(`${READ_FAILURE_PREFIX}: ${cause instanceof Error ? cause.message : String(cause)}`, request.atMs)
    );
  }
}
function obstructedOpen(filePath, issue) {
  return {
    kind: WorkspaceTextResultKinds.Obstructed,
    filePath,
    issue
  };
}
function obstructedEdit(filePath, issue) {
  return {
    kind: WorkspaceTextResultKinds.Obstructed,
    filePath,
    issue
  };
}
function obstructedCheckpoint(filePath, issue) {
  return {
    kind: WorkspaceTextResultKinds.Obstructed,
    filePath,
    issue
  };
}
function obstructedExport(filePath, issue) {
  return {
    kind: WorkspaceTextResultKinds.Obstructed,
    filePath,
    issue
  };
}
function obstructedRead(filePath, issue) {
  return {
    kind: WorkspaceTextResultKinds.Obstructed,
    filePath,
    issue
  };
}
function runtimeIssue3(message2, atMs) {
  return {
    message: message2,
    level: ISSUE_LEVEL_ERROR,
    source: ISSUE_SOURCE_COMMAND,
    atMs
  };
}

// src/app/workspace/file-tree.ts
var FILE_TREE_FORWARD_STEP = 1;
var FILE_TREE_BACKWARD_STEP = -1;
function updateTreeFromKey(msg, model, nowMs, deps) {
  const modified = updateModifiedTreeKey(msg, model, nowMs, deps.fileSystem);
  if (modified != null) return modified;
  const navigation = updateTreeNavigationFromKey(msg, model);
  if (navigation != null) {
    return [navigation, []];
  }
  const inline = updateInlineDirectoryKey(msg, model, { fileSystem: deps.fileSystem, nowMs });
  if (inline != null) return inline;
  if (isWorkspaceRefreshKey(msg)) {
    return changeDirectory(model, model.cwd, DIRECTORY_ACTION_REFRESH, nowMs, deps.fileSystem);
  }
  if (isWorkspaceBackKey(msg)) {
    return openParentDirectory(model, nowMs, deps.fileSystem);
  }
  return isWorkspaceOpenKey(msg) ? openSelectedTreeEntry(model, nowMs, deps) : [model, []];
}
function updateModifiedTreeKey(msg, model, nowMs, fileSystem) {
  if (msg.alt && msg.key === WorkspaceKeys.ArrowUp) {
    return openParentDirectory(model, nowMs, fileSystem);
  }
  if (msg.ctrl || msg.alt) {
    return msg.ctrl && msg.key === WorkspaceKeys.R ? changeDirectory(model, model.cwd, DIRECTORY_ACTION_REFRESH, nowMs, fileSystem) : [model, []];
  }
  return void 0;
}
function updateTreeNavigationFromKey(msg, model) {
  if (isWorkspaceDownKey(msg)) {
    return moveFileSearchSelection(model, FILE_TREE_FORWARD_STEP);
  }
  if (isWorkspaceUpKey(msg)) {
    return moveFileSearchSelection(model, FILE_TREE_BACKWARD_STEP);
  }
  return void 0;
}
function openParentDirectory(model, nowMs, fileSystem) {
  const parent = fileSystem.dirname(model.cwd);
  return parent === model.cwd ? [model, []] : changeDirectory(model, parent, DIRECTORY_ACTION_OPEN, nowMs, fileSystem);
}
function openSelectedTreeEntry(model, nowMs, deps) {
  const entry = selectedFileSearchEntry(model);
  if (entry == null) {
    return [model, []];
  }
  return openWorkspaceFileEntry(model, entry, nowMs, deps);
}
function openWorkspaceFileEntry(model, entry, nowMs, deps) {
  if (entry.kind === FileEntryKinds.Directory || entry.kind === FileEntryKinds.Parent) {
    return changeDirectory(model, entry.path, DIRECTORY_ACTION_OPEN, nowMs, deps.fileSystem);
  }
  return openEditorEntry(model, entry.path, nowMs, deps);
}
function openEditorEntry(model, path, nowMs, deps) {
  const atMs = nowMs();
  const withCurrentBuffer = syncActiveWorkspaceBufferRecord(model);
  const existingBuffer = findWorkspaceBufferRecordByPath(withCurrentBuffer, path);
  if (existingBuffer != null) {
    return [activateWorkspaceBufferRecord(withCurrentBuffer, existingBuffer, atMs), []];
  }
  const requestId = model.textRequestId + 1;
  return [withFocusPane({
    ...clearActiveWorkspaceBuffer(withCurrentBuffer),
    textRequestId: requestId,
    textAuthority: pendingWorkspaceTextOpen(model.textRuntimeProfile, path, requestId, atMs),
    viewMode: ViewModes.Source
  }, FocusPanes.Editor), [
    createWorkspaceTextOpenCmd({
      requestId,
      filePath: path,
      editorFile: deps.editorFile,
      productionTextSession: deps.productionTextSession,
      atMs,
      aperture: defaultWorkspaceTextAperture()
    })
  ]];
}
function openDirectory(model, cwd, fileSystem) {
  return fileSearchWithInput({
    ...model,
    cwd,
    entries: fileSystem.loadEntries(cwd),
    fileTree: void 0,
    fileHoveredIndex: void 0,
    selectedIndex: 0
  }, cwd === model.cwd ? fileSearchState(model) : EMPTY_FILE_SEARCH);
}
function changeDirectory(model, cwd, action, nowMs, fileSystem) {
  try {
    return [openDirectory(model, cwd, fileSystem), []];
  } catch (cause) {
    return directoryChangeFailure(model, cwd, action, cause instanceof Error ? cause : String(cause), { fileSystem, nowMs });
  }
}

// src/app/workspace/workspace-save-key.ts
function updateSaveKey(msg, model, context) {
  if (!msg.ctrl || msg.alt || msg.key !== WorkspaceKeys.S) {
    return void 0;
  }
  return saveWorkspace(model, context);
}
function saveWorkspace(model, context) {
  if (model.editor == null) {
    return [model, []];
  }
  if (model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened) {
    return saveProductionText(model, context);
  }
  return [model, []];
}
function saveProductionText(model, context) {
  if (model.textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened || model.textAuthority.cache == null || hasUnresolvedTextIntent(model.textAuthority)) {
    return [model, []];
  }
  const requestId = model.textRequestId + 1;
  const base = {
    requestId,
    filePath: model.textAuthority.filePath,
    bufferId: model.textAuthority.bufferId,
    productionTextSession: context.deps.productionTextSession,
    atMs: context.nowMs()
  };
  return [{
    ...model,
    textRequestId: requestId
  }, [
    createWorkspaceTextExportCmd({
      ...base,
      basisHeadId: model.textAuthority.cache.textBasis.basisHeadId,
      byteRange: model.textAuthority.cache.textBasis.byteRange,
      hostBasis: model.textAuthority.hostBasis,
      hostFingerprint: model.textAuthority.hostFingerprint,
      editorFile: context.deps.editorFile
    })
  ]];
}
function hasUnresolvedProductionTextIntent(model) {
  return model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened && hasUnresolvedTextIntent(model.textAuthority);
}
function hasUnresolvedTextIntent(authority) {
  return authority.pendingIntentStatus != null && authority.pendingIntentStatus !== WorkspaceTextIntentStatuses.Admitted;
}

// src/ports/jedit-why-range.ts
var RESULT_PRODUCED = "produced";
var RESULT_UNAVAILABLE = "unavailable";
var JeditWhyRangeResultKinds = Object.freeze({
  Produced: RESULT_PRODUCED,
  Unavailable: RESULT_UNAVAILABLE
});
var JeditWhyRangeOriginKinds = Object.freeze({
  Imported: "IMPORTED",
  Rewrite: "REWRITE",
  Unavailable: "UNAVAILABLE"
});
var JeditWhyRangeCoverageKinds = Object.freeze({
  Complete: "COMPLETE",
  Partial: "PARTIAL"
});
var JeditWhyRangeProducerEvidenceKinds = Object.freeze({
  Unavailable: "UNAVAILABLE"
});

// src/app/workspace/workspace-text-position.ts
var FIRST_LINE4 = 0;
var FIRST_COLUMN2 = 0;
var LINE_FEED3 = "\n";
var HIGH_SURROGATE_START2 = 55296;
var HIGH_SURROGATE_END2 = 56319;
var LOW_SURROGATE_START2 = 56320;
var LOW_SURROGATE_END2 = 57343;
function positionAfterInsertedText(position, insertText4) {
  const lines = insertText4.split(LINE_FEED3);
  if (lines.length === 1) {
    return {
      row: position.row,
      column: position.column + insertText4.length
    };
  }
  return {
    row: position.row + lines.length - 1,
    column: lines[lines.length - 1]?.length ?? FIRST_COLUMN2
  };
}
function previousTextPosition(lines, position) {
  const row = clampRow(lines, position.row);
  const line = lines[row] ?? "";
  const column = Math.max(FIRST_COLUMN2, Math.min(position.column, line.length));
  if (column > FIRST_COLUMN2) {
    return {
      row,
      column: previousUtf16Boundary(line, column)
    };
  }
  if (row === FIRST_LINE4) {
    return {
      row,
      column: FIRST_COLUMN2
    };
  }
  return {
    row: row - 1,
    column: (lines[row - 1] ?? "").length
  };
}
function byteOffsetForTextPosition(lines, position) {
  const lineColumn = lineColumnForTextPosition(lines, position);
  return requiredCoordinate(
    byteOffsetFromLineColumn(joinLines(lines), lineColumn),
    "UI line-column does not identify a UTF-8 boundary"
  );
}
function lineColumnForTextPosition(lines, position) {
  const row = clampRow(lines, position.row);
  const line = lines[row] ?? "";
  const column = Math.max(FIRST_COLUMN2, Math.min(position.column, line.length));
  return makeLineColumn(
    requiredCoordinate(makeZeroBasedLineIndex(row), "UI row is not a valid line index"),
    requiredCoordinate(makeUtf16Offset(column), "UI column is not a valid UTF-16 offset")
  );
}
function nextByteOffset(lines, position) {
  const row = clampRow(lines, position.row);
  const line = lines[row] ?? "";
  const column = nextUtf16Boundary(line, position.column);
  return byteOffsetForTextPosition(lines, { row, column });
}
function previousByteOffset(lines, position) {
  return byteOffsetForTextPosition(lines, previousTextPosition(lines, position));
}
function clampRow(lines, row) {
  return Math.max(FIRST_LINE4, Math.min(row, Math.max(FIRST_LINE4, lines.length - 1)));
}
function nextUtf16Boundary(line, column) {
  const clamped = Math.max(FIRST_COLUMN2, Math.min(column, line.length));
  if (clamped >= line.length) {
    return line.length;
  }
  return isHighSurrogate2(line.charCodeAt(clamped)) && isLowSurrogate2(line.charCodeAt(clamped + 1)) ? clamped + 2 : clamped + 1;
}
function previousUtf16Boundary(line, column) {
  const clamped = Math.max(FIRST_COLUMN2, Math.min(column, line.length));
  if (clamped <= FIRST_COLUMN2) {
    return FIRST_COLUMN2;
  }
  return isLowSurrogate2(line.charCodeAt(clamped - 1)) && isHighSurrogate2(line.charCodeAt(clamped - 2)) ? clamped - 2 : clamped - 1;
}
function isHighSurrogate2(value) {
  return value >= HIGH_SURROGATE_START2 && value <= HIGH_SURROGATE_END2;
}
function isLowSurrogate2(value) {
  return value >= LOW_SURROGATE_START2 && value <= LOW_SURROGATE_END2;
}
function requiredCoordinate(result, message2) {
  if (!result.ok) {
    throw new WorkspaceTextCoordinateError(message2);
  }
  return result.value;
}
var WorkspaceTextCoordinateError = class extends Error {
  constructor(message2) {
    super(message2);
    this.name = "WorkspaceTextCoordinateError";
  }
};

// src/app/workspace/workspace-inline-panel.ts
var WORKSPACE_INLINE_PANEL_TONE = Object.freeze({
  Info: "info",
  Warning: "warning"
});
function workspaceWhyRangeInlinePanelContent(request) {
  return {
    title: request.title,
    message: request.message,
    tone: request.tone,
    detailRows: request.detailRows,
    basisHeadId: request.report.witness.basisHeadId,
    bufferId: request.bufferId,
    whyRangeReport: request.report
  };
}
function anchoredWorkspaceInlinePanel(editor, panel) {
  return workspaceInlinePanelAtAnchor(panel, workspaceInlinePanelAnchorFromEditor(editor));
}
function workspaceInlinePanelAnchorFromEditor(editor) {
  return {
    row: editor.cursorRow,
    column: editor.cursorCol
  };
}
function workspaceInlinePanelAtAnchor(panel, anchor) {
  const base = workspaceInlinePanelBaseAtAnchor(panel, anchor);
  if (panel.whyRangeReport == null) {
    return panel.bufferId == null ? base : { ...base, bufferId: panel.bufferId };
  }
  return {
    ...base,
    basisHeadId: panel.whyRangeReport.witness.basisHeadId,
    bufferId: panel.bufferId,
    whyRangeReport: panel.whyRangeReport
  };
}
function clearWorkspaceInlinePanelAfterKey(msg, model) {
  if (model.inlinePanel == null) {
    return model;
  }
  return shouldKeepWorkspaceInlinePanel(msg, model, model.inlinePanel) ? model : { ...model, inlinePanel: void 0 };
}
function workspaceInlinePanelWhyRangeReport(model) {
  const panel = model.inlinePanel;
  return panel?.whyRangeReport != null && workspaceInlinePanelMatchesModel(model, panel) ? panel.whyRangeReport : void 0;
}
function shouldKeepWorkspaceInlinePanel(msg, model, panel) {
  return msg.key !== WorkspaceKeys.Escape && workspaceInlinePanelMatchesModel(model, panel);
}
function workspaceInlinePanelMatchesModel(model, panel) {
  const editor = model.editor;
  return sourceEditorOwnsInlinePanel(model) && editor != null && editor.cursorRow === panel.anchorRow && editor.cursorCol === panel.anchorColumn && workspaceInlinePanelEvidenceIsCoherent(panel) && inlinePanelMatchesActiveBuffer(model, panel) && workspaceInlinePanelBasisMatchesModel(model, panel.basisHeadId);
}
function workspaceInlinePanelBaseAtAnchor(panel, anchor) {
  return {
    title: panel.title,
    message: panel.message,
    tone: panel.tone,
    anchorRow: anchor.row,
    anchorColumn: anchor.column,
    detailRows: panel.detailRows == null ? void 0 : [...panel.detailRows]
  };
}
function workspaceInlinePanelEvidenceIsCoherent(panel) {
  return panel.whyRangeReport == null ? panel.basisHeadId == null : panel.bufferId.length > 0 && panel.basisHeadId === panel.whyRangeReport.witness.basisHeadId;
}
function workspaceInlinePanelBasisMatchesModel(model, basisHeadId) {
  if (basisHeadId == null) {
    return true;
  }
  return model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened && model.textAuthority.durability.causal.kind === WorkspaceBufferCausalDurabilityKinds.Admitted && model.textAuthority.durability.causal.headId === basisHeadId;
}
function sourceEditorOwnsInlinePanel(model) {
  return model.focusPane === FocusPanes.Editor && model.viewMode === ViewModes.Source && model.quitConfirmOpen !== true && model.settingsOpen !== true && model.startupFileModalOpen !== true && model.commandLine.active !== true;
}
function inlinePanelMatchesActiveBuffer(model, panel) {
  if (panel.bufferId == null) {
    return true;
  }
  return model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened && model.textAuthority.bufferId === panel.bufferId;
}

// src/app/workspace/workspace-why-range-details.ts
var DETAIL_ROW_LIMIT = 24;
var OMITTED_DETAIL_ROW = "...";
var DETAIL_FIELD_VALUE_SEPARATOR = "=";
var DETAIL_FIELD_SEPARATOR = " ";
var RANGE_BOUNDARY_SEPARATOR = "..";
var WHY_DETAIL_FIELDS = Object.freeze({
  BasisHeadId: "basisHeadId",
  BlobId: "blobId",
  CausalAnchorId: "causalAnchorId",
  CausalAnchorReceiptId: "causalAnchorReceiptId",
  CheckpointId: "checkpointId",
  Code: "code",
  Coverage: "coverage",
  CreatedAtTickId: "createdAtTickId",
  DiffId: "diffId",
  HeadId: "headId",
  InitialHeadId: "initialHeadId",
  InspectedFactCount: "inspectedFactCount",
  LeafId: "leafId",
  NextHeadId: "nextHeadId",
  Origin: "origin",
  ProducerEvidence: "producerEvidence",
  Range: "range",
  Reason: "reason",
  RewriteId: "rewriteId",
  Span: "span",
  TextTickReceiptId: "textTickReceiptId"
});
function jeditWhyRangeDetailRows(report) {
  const { witness } = report;
  if (witness.result.kind !== RESULT_PRODUCED) {
    return [
      detailField(WHY_DETAIL_FIELDS.Code, witness.result.code),
      detailField(WHY_DETAIL_FIELDS.Reason, witness.result.reason)
    ];
  }
  const rows = [
    detailField(WHY_DETAIL_FIELDS.BasisHeadId, witness.basisHeadId),
    detailRow([
      detailField(WHY_DETAIL_FIELDS.Range, formatRange(witness.queriedRange)),
      detailField(WHY_DETAIL_FIELDS.Coverage, witness.result.coverage.kind)
    ]),
    ...witness.result.fragments.flatMap(fragmentDetailRows),
    ...witness.result.relatedCheckpoints.flatMap(checkpointDetailRows),
    detailField(WHY_DETAIL_FIELDS.InspectedFactCount, witness.result.inspectedFactCount)
  ];
  return boundedDetailRows(rows);
}
function fragmentDetailRows(fragment) {
  return [
    detailRow([
      detailField(WHY_DETAIL_FIELDS.Span, formatRange(fragment.coveredRange)),
      detailField(WHY_DETAIL_FIELDS.LeafId, fragment.leafId),
      detailField(WHY_DETAIL_FIELDS.BlobId, fragment.blobId)
    ]),
    ...originDetailRows(fragment)
  ];
}
function originDetailRows(fragment) {
  const origin = fragment.origin;
  if (origin.kind === JeditWhyRangeOriginKinds.Imported) {
    return [detailRow([
      detailField(WHY_DETAIL_FIELDS.Origin, origin.kind),
      detailField(WHY_DETAIL_FIELDS.InitialHeadId, origin.initialHeadId),
      detailField(WHY_DETAIL_FIELDS.CreatedAtTickId, origin.createdAtTickId)
    ])];
  }
  if (origin.kind === JeditWhyRangeOriginKinds.Rewrite) {
    return [
      detailRow([
        detailField(WHY_DETAIL_FIELDS.Origin, origin.kind),
        detailField(WHY_DETAIL_FIELDS.RewriteId, origin.rewriteId),
        detailField(WHY_DETAIL_FIELDS.DiffId, origin.diffId)
      ]),
      detailRow([
        detailField(WHY_DETAIL_FIELDS.TextTickReceiptId, origin.textTickReceiptId),
        detailField(WHY_DETAIL_FIELDS.BasisHeadId, origin.basisHeadId),
        detailField(WHY_DETAIL_FIELDS.NextHeadId, origin.nextHeadId)
      ]),
      detailRow([
        detailField(WHY_DETAIL_FIELDS.ProducerEvidence, origin.producerEvidence.kind),
        detailField(WHY_DETAIL_FIELDS.Code, origin.producerEvidence.code)
      ])
    ];
  }
  return [detailRow([
    detailField(WHY_DETAIL_FIELDS.Origin, origin.kind),
    detailField(WHY_DETAIL_FIELDS.Code, origin.code)
  ])];
}
function checkpointDetailRows(checkpoint) {
  const rows = [
    detailRow([
      detailField(WHY_DETAIL_FIELDS.CheckpointId, checkpoint.checkpointId),
      detailField(WHY_DETAIL_FIELDS.HeadId, checkpoint.headId),
      detailField(WHY_DETAIL_FIELDS.Reason, checkpoint.reason)
    ])
  ];
  return checkpoint.anchorAssociation == null ? rows : [
    ...rows,
    detailRow([
      detailField(WHY_DETAIL_FIELDS.CausalAnchorId, checkpoint.anchorAssociation.causalAnchorId),
      detailField(WHY_DETAIL_FIELDS.CausalAnchorReceiptId, checkpoint.anchorAssociation.causalAnchorReceiptId)
    ])
  ];
}
function boundedDetailRows(rows) {
  return rows.length <= DETAIL_ROW_LIMIT ? rows : [...rows.slice(0, DETAIL_ROW_LIMIT - 1), OMITTED_DETAIL_ROW];
}
function formatRange(range) {
  return `${String(range.startByte)}${RANGE_BOUNDARY_SEPARATOR}${String(range.endByte)}`;
}
function detailField(field, value) {
  return `${field}${DETAIL_FIELD_VALUE_SEPARATOR}${String(value)}`;
}
function detailRow(fields) {
  return fields.join(DETAIL_FIELD_SEPARATOR);
}

// src/app/workspace/workspace-why-range.ts
var FIRST_ROW = 0;
var FIRST_COLUMN3 = 0;
var NEXT_COLUMN = 1;
var ZERO_LENGTH = 0;
var EMPTY_CHARACTER = "";
var WHY_REPORT_OBSTRUCTION_KIND = "obstruction";
var WHY_RANGE_I18N_KEYS = Object.freeze({
  ObstructedTitle: "why.range_obstructed_title"
});
function jeditWhyRangeAtCursor(editor) {
  if (editor == null) {
    return void 0;
  }
  const row = clampedRow(editor);
  const line = editor.lines[row] ?? EMPTY_CHARACTER;
  if (line.length === ZERO_LENGTH) {
    return void 0;
  }
  const anchorColumn = anchoredColumn(line, editor.cursorCol);
  if (!isWhyRangeCharacter(line[anchorColumn] ?? EMPTY_CHARACTER)) {
    return void 0;
  }
  const startColumn = scanRangeStart(line, anchorColumn);
  const endColumn = scanRangeEnd(line, anchorColumn);
  const range = makeTextByteRange(
    byteOffsetForTextPosition(editor.lines, { row, column: startColumn }),
    byteOffsetForTextPosition(editor.lines, { row, column: endColumn })
  );
  return range.ok ? range.value : void 0;
}
function createWorkspaceWhyRangeCmd(request) {
  return async () => {
    const explainOutcome = await request.productionTextSession.explainRange({
      bufferId: request.bufferId,
      range: request.range,
      atMs: request.atMs
    });
    return {
      type: WorkspaceMessageTypes.WhyRangeResult,
      bufferId: request.bufferId,
      outcome: workspaceWhyRangeOutcomeFromProduction(explainOutcome),
      fallbackReport: request.fallbackReport,
      anchor: request.anchor,
      atMs: request.atMs
    };
  };
}
function applyWorkspaceWhyRangeResult(msg, model) {
  if (!whyRangeResultMatchesActiveBuffer(model, msg.bufferId)) {
    return [model, []];
  }
  if (msg.outcome.kind === WorkspaceWhyRangeOutcomeKinds.Range && !workspaceInlinePanelBasisMatchesModel(model, msg.outcome.report.witness.basisHeadId)) {
    return [model, []];
  }
  const report = whyInlinePanelReportFromRange(
    msg.outcome,
    msg.fallbackReport,
    model.i18n
  );
  return [modelWithWorkspaceInlinePanelAtAnchor(model, report, msg.anchor), []];
}
function jeditWhyReportTone(report) {
  return report.kind === WHY_REPORT_OBSTRUCTION_KIND ? WORKSPACE_INLINE_PANEL_TONE.Warning : WORKSPACE_INLINE_PANEL_TONE.Info;
}
function workspaceWhyRangeOutcomeFromProduction(explainOutcome) {
  return explainOutcome.kind === ProductionTextSessionOutcomeKinds.RangeExplained ? {
    kind: WorkspaceWhyRangeOutcomeKinds.Range,
    report: explainOutcome.report
  } : {
    kind: WorkspaceWhyRangeOutcomeKinds.Obstructed,
    obstruction: explainOutcome.obstruction
  };
}
function whyRangeResultMatchesActiveBuffer(model, bufferId) {
  return model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened && model.textAuthority.bufferId === bufferId;
}
function modelWithWorkspaceInlinePanel(model, report) {
  if (model.editor == null) {
    return model;
  }
  const content = workspaceInlinePanelReportForModel(model, report);
  return content == null ? model : {
    ...model,
    inlinePanel: anchoredWorkspaceInlinePanel(model.editor, content)
  };
}
function modelWithWorkspaceInlinePanelAtAnchor(model, report, anchor) {
  if (model.editor == null || model.editor.cursorRow !== anchor.row || model.editor.cursorCol !== anchor.column) {
    return model;
  }
  const content = workspaceInlinePanelReportForModel(model, report);
  return content == null ? model : {
    ...model,
    inlinePanel: workspaceInlinePanelAtAnchor(content, anchor)
  };
}
function workspaceInlinePanelReportForModel(model, report) {
  if (report.whyRangeReport != null) {
    return model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened ? workspaceWhyRangeInlinePanelContent({
      title: report.title,
      message: report.message,
      tone: report.tone,
      detailRows: report.detailRows,
      bufferId: model.textAuthority.bufferId,
      report: report.whyRangeReport
    }) : null;
  }
  return model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened ? { ...report, bufferId: model.textAuthority.bufferId } : report;
}
function whyInlinePanelReportFromRange(outcome, fallbackReport, i18n) {
  if (outcome.kind === WorkspaceWhyRangeOutcomeKinds.Range) {
    return {
      title: outcome.report.title,
      message: outcome.report.message,
      detailRows: jeditWhyRangeDetailRows(outcome.report),
      whyRangeReport: outcome.report,
      tone: outcome.report.witness.result.kind === RESULT_PRODUCED ? WORKSPACE_INLINE_PANEL_TONE.Info : WORKSPACE_INLINE_PANEL_TONE.Warning
    };
  }
  if (outcome.kind === WorkspaceWhyRangeOutcomeKinds.Obstructed) {
    return {
      title: i18n.t(WHY_RANGE_I18N_KEYS.ObstructedTitle),
      message: `${outcome.obstruction.code}: ${outcome.obstruction.issue.message}`,
      tone: WORKSPACE_INLINE_PANEL_TONE.Warning
    };
  }
  return {
    title: fallbackReport.title,
    message: fallbackReport.message,
    tone: jeditWhyReportTone(fallbackReport)
  };
}
function clampedRow(editor) {
  return Math.max(FIRST_ROW, Math.min(editor.cursorRow, Math.max(FIRST_ROW, editor.lines.length - NEXT_COLUMN)));
}
function anchoredColumn(line, cursorCol) {
  const clampedColumn = Math.max(FIRST_COLUMN3, Math.min(cursorCol, line.length));
  return clampedColumn === line.length ? Math.max(FIRST_COLUMN3, clampedColumn - NEXT_COLUMN) : clampedColumn;
}
function scanRangeStart(line, anchorColumn) {
  let column = anchorColumn;
  while (column > FIRST_COLUMN3 && isWhyRangeCharacter(line[column - NEXT_COLUMN] ?? EMPTY_CHARACTER)) {
    column -= NEXT_COLUMN;
  }
  return column;
}
function scanRangeEnd(line, anchorColumn) {
  let column = anchorColumn + NEXT_COLUMN;
  while (column < line.length && isWhyRangeCharacter(line[column] ?? EMPTY_CHARACTER)) {
    column += NEXT_COLUMN;
  }
  return column;
}
function isWhyRangeCharacter(character) {
  return character.trim().length > ZERO_LENGTH;
}

// src/app/workspace/command-line-dispatch.ts
var EMPTY_COMMAND_ARGUMENT = "";
var NO_WHITESPACE_INDEX = -1;
var DIRECTORY_LABEL_SUFFIX = "/";
var PARENT_DIRECTORY_LABEL = "../";
var WHY_REPORT_OBSTRUCTION_KIND2 = "obstruction";
var CAUSAL_COMMAND_UNAVAILABLE_TITLE = "Echo operation unavailable";
var CAUSAL_COMMAND_UNAVAILABLE_MESSAGE = "This command requires an installed generated Edict operation and a basis-pinned Echo observation.";
function dispatchWorkspaceCommandLine(model, context) {
  const command = parseWorkspaceCommandLine(model.commandLine.input);
  if (command == null) {
    return [invalidateWorkspaceCommandLine(model), []];
  }
  if (isEditCommand(command.name)) {
    return dispatchEditCommand(model, command.argument, context);
  }
  if (isCausalCommand(command.name)) {
    return dispatchCausalCommandUnavailable(model, context);
  }
  if (isHelpCommand(command.name)) {
    return dispatchHelpCommand(model, command.argument, context);
  }
  if (!hasNoArgument(command)) {
    return [invalidateWorkspaceCommandLine(model), []];
  }
  return dispatchNoArgumentCommand(model, command, context);
}
function dispatchCausalCommandUnavailable(model, context) {
  return pushNotificationToast(
    closeWorkspaceCommandLine(model),
    {
      title: CAUSAL_COMMAND_UNAVAILABLE_TITLE,
      message: CAUSAL_COMMAND_UNAVAILABLE_MESSAGE,
      variant: NotificationVariants.Toast,
      tone: NotificationTones.Warning,
      placement: NotificationPlacements.LowerRight
    },
    context.nowMs(),
    context.createNotificationTickCmd
  );
}
function isCausalCommand(name) {
  return name === WorkspaceCommandNames.TimeTravelDebugger || name === WorkspaceCommandNames.Strand || name === WorkspaceCommandNames.Braid;
}
function dispatchHelpCommand(model, argument2, context) {
  const commandName = argument2.length === 0 ? void 0 : argument2;
  const closed = closeWorkspaceCommandLine(model);
  const report = {
    title: workspaceCommandHelpTitle(commandName),
    message: workspaceCommandHelpLines(commandName).join("\n"),
    tone: WORKSPACE_INLINE_PANEL_TONE.Info
  };
  return closed.editor == null ? pushHelpReportToast(closed, report, context) : [modelWithWorkspaceInlinePanel(closed, report), []];
}
function dispatchNoArgumentCommand(model, command, context) {
  if (isWriteCommand(command.name)) {
    return saveWorkspace(closeWorkspaceCommandLine(model), context);
  }
  if (isQuitCommand(command.name)) {
    return dispatchQuitCommand(model);
  }
  if (isForceQuitCommand(command.name)) {
    return [closeWorkspaceCommandLine(model), [quit()]];
  }
  if (isWhyCommand(command.name)) {
    return dispatchWhyCommand(model, context);
  }
  return isWriteQuitCommand(command.name) ? dispatchWriteQuitCommand(model, context) : [invalidateWorkspaceCommandLine(model), []];
}
function dispatchEditCommand(model, argument2, context) {
  if (argument2.length === 0) {
    return [invalidateWorkspaceCommandLine(model), []];
  }
  return openWorkspaceFileEntry(
    closeWorkspaceCommandLine(model),
    editCommandFileEntry(model, argument2, context),
    context.nowMs,
    context.deps
  );
}
function dispatchQuitCommand(model) {
  return [
    {
      ...closeWorkspaceCommandLine(model),
      quitConfirmOpen: true
    },
    []
  ];
}
function dispatchWriteQuitCommand(model, context) {
  const baseModel = closeWorkspaceCommandLine(model);
  const blocksQuit = hasUnresolvedProductionTextIntent(baseModel);
  const [savedModel, commands] = saveWorkspace(
    baseModel,
    context
  );
  if (blocksQuit) {
    return [savedModel, commands];
  }
  if (shouldDeferWriteQuit(baseModel, savedModel)) {
    return [
      {
        ...savedModel,
        quitConfirmOpen: false,
        quitAfterSaveRequestId: savedModel.textRequestId
      },
      commands
    ];
  }
  return [
    {
      ...savedModel,
      quitConfirmOpen: true
    },
    commands
  ];
}
function shouldDeferWriteQuit(beforeSave, savedModel) {
  return savedModel.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened && savedModel.textRequestId !== beforeSave.textRequestId;
}
function dispatchWhyCommand(model, context) {
  const report = explainLastJeditCommand(model.editor, model.textAuthority);
  const range = jeditWhyRangeAtCursor(model.editor);
  if (report.kind === WHY_REPORT_OBSTRUCTION_KIND2 && report.code === JEDIT_WHY_NO_EVENT_OBSTRUCTION_CODE && range != null && model.editor != null && model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened) {
    return [
      closeWorkspaceCommandLine(model),
      [createWorkspaceWhyRangeCmd({
        bufferId: model.textAuthority.bufferId,
        range,
        productionTextSession: context.deps.productionTextSession,
        fallbackReport: report,
        anchor: workspaceInlinePanelAnchorFromEditor(model.editor),
        atMs: context.nowMs()
      })]
    ];
  }
  const closed = closeWorkspaceCommandLine(model);
  return closed.editor == null ? pushWhyReportToast(closed, report, context) : [modelWithWorkspaceInlinePanel(closed, {
    title: report.title,
    message: report.message,
    tone: jeditWhyReportTone(report)
  }), []];
}
function pushWhyReportToast(model, report, context) {
  const tone = report.kind === WHY_REPORT_OBSTRUCTION_KIND2 ? NotificationTones.Warning : NotificationTones.Info;
  return pushNotificationToast(
    closeWorkspaceCommandLine(model),
    {
      title: report.title,
      message: report.message,
      variant: NotificationVariants.Toast,
      tone,
      placement: NotificationPlacements.LowerRight
    },
    context.nowMs(),
    context.createNotificationTickCmd
  );
}
function pushHelpReportToast(model, report, context) {
  return pushNotificationToast(
    closeWorkspaceCommandLine(model),
    {
      title: report.title,
      message: report.message,
      variant: NotificationVariants.Toast,
      tone: NotificationTones.Info,
      placement: NotificationPlacements.LowerRight
    },
    context.nowMs(),
    context.createNotificationTickCmd
  );
}
function editCommandFileEntry(model, argument2, context) {
  return cwdEntries(model).find((entry) => editArgumentMatchesEntry(entry, argument2)) ?? {
    kind: FileEntryKinds.File,
    name: argument2,
    path: editCommandFilePath(model.cwd, argument2, context)
  };
}
function editArgumentMatchesEntry(entry, argument2) {
  return entry.path === argument2 || entry.name === argument2 || editCommandEntryLabel(entry) === argument2;
}
function editCommandEntryLabel(entry) {
  if (entry.kind === FileEntryKinds.Parent) {
    return PARENT_DIRECTORY_LABEL;
  }
  return entry.kind === FileEntryKinds.Directory ? `${entry.name}${DIRECTORY_LABEL_SUFFIX}` : entry.name;
}
function editCommandFilePath(cwd, argument2, context) {
  return context.deps.fileSystem.resolve(cwd, argument2);
}
function parseWorkspaceCommandLine(input) {
  const trimmed = input.trim();
  if (trimmed.length === 0) {
    return void 0;
  }
  const commandEndIndex = firstWhitespaceIndex(trimmed);
  return commandEndIndex === NO_WHITESPACE_INDEX ? { name: trimmed.toLowerCase(), argument: EMPTY_COMMAND_ARGUMENT } : {
    name: trimmed.slice(0, commandEndIndex).toLowerCase(),
    argument: trimmed.slice(commandEndIndex).trim()
  };
}
function firstWhitespaceIndex(input) {
  return input.search(/\s/);
}
function hasNoArgument(command) {
  return command.argument === EMPTY_COMMAND_ARGUMENT;
}
function isEditCommand(name) {
  return name === WorkspaceCommandNames.Edit || name === WorkspaceCommandNames.EditAlias;
}
function isWriteCommand(name) {
  return name === WorkspaceCommandNames.Write || name === WorkspaceCommandNames.WriteAlias;
}
function isQuitCommand(name) {
  return name === WorkspaceCommandNames.Quit || name === WorkspaceCommandNames.QuitAlias;
}
function isForceQuitCommand(name) {
  return name === WorkspaceCommandNames.QuitBang || name === WorkspaceCommandNames.QuitBangAlias;
}
function isWriteQuitCommand(name) {
  return name === WorkspaceCommandNames.WriteQuit || name === WorkspaceCommandNames.WriteQuitAlias;
}
function isWhyCommand(name) {
  return name === WorkspaceCommandNames.Why;
}
function isHelpCommand(name) {
  return name === WorkspaceCommandNames.Help;
}

// src/app/workspace/workspace-completion-match.ts
var COMPLETION_FUZZY_MIN_QUERY_LENGTH = 2;
var COMPLETION_NEXT_CHARACTER_STEP = 1;
function workspaceCompletionMatches(label, query) {
  const normalizedQuery = query.toLowerCase();
  return normalizedQuery.length === 0 || fuzzyCompletionMatch(label.toLowerCase(), normalizedQuery);
}
function fuzzyCompletionMatch(label, query) {
  if (query.length < COMPLETION_FUZZY_MIN_QUERY_LENGTH) {
    return label.startsWith(query);
  }
  let labelIndex = 0;
  for (const character of query) {
    const nextIndex = label.indexOf(character, labelIndex);
    if (nextIndex < 0) {
      return false;
    }
    labelIndex = nextIndex + COMPLETION_NEXT_CHARACTER_STEP;
  }
  return true;
}

// src/app/workspace/workspace-file-completion.ts
var WORKSPACE_FILE_PROVIDER_ID = "workspace-file";
var FILE_COMPLETION_PARENT_LABEL = "../";
var FILE_COMPLETION_DIRECTORY_SUFFIX = "/";
var FILE_COMPLETION_FILE_DETAIL = "File";
var FILE_COMPLETION_DIRECTORY_DETAIL = "Directory";
var FILE_COMPLETION_PARENT_DETAIL = "Parent directory";
function workspaceFileCompletionItems(entries, context) {
  return workspaceFileCompletionEntries(entries, context).map((entry) => workspaceFileCompletionItem(entry, context));
}
function workspaceFileCompletionEntries(entries, context) {
  return entries.filter(
    (entry) => workspaceCompletionMatches(fileCompletionLabel(entry), context.query)
  );
}
function workspaceFileCompletionItem(entry, context) {
  return {
    id: `file:${entry.path}`,
    label: fileCompletionLabel(entry),
    detail: fileCompletionDetail(entry),
    kind: fileCompletionKind(entry),
    providerId: WORKSPACE_FILE_PROVIDER_ID,
    previewRequestId: entry.path,
    replacement: {
      start: context.replacementStart,
      end: context.replacementEnd,
      text: fileCompletionReplacement(entry)
    }
  };
}
function fileCompletionLabel(entry) {
  if (entry.kind === FileEntryKinds.Parent) {
    return FILE_COMPLETION_PARENT_LABEL;
  }
  if (entry.kind === FileEntryKinds.Directory) {
    return `${entry.name}${FILE_COMPLETION_DIRECTORY_SUFFIX}`;
  }
  return entry.name;
}
function fileCompletionReplacement(entry) {
  return fileCompletionLabel(entry);
}
function fileCompletionDetail(entry) {
  if (entry.kind === FileEntryKinds.Parent) {
    return FILE_COMPLETION_PARENT_DETAIL;
  }
  return entry.kind === FileEntryKinds.Directory ? FILE_COMPLETION_DIRECTORY_DETAIL : FILE_COMPLETION_FILE_DETAIL;
}
function fileCompletionKind(entry) {
  return entry.kind === FileEntryKinds.File ? INLINE_COMPLETION_ITEM_KIND.File : INLINE_COMPLETION_ITEM_KIND.Directory;
}

// src/app/workspace/command-completion.ts
var VIM_COMMAND_PROVIDER_ID = "vim-command";
var VIM_COMMAND_ARGUMENT_PROVIDER_ID = "vim-command-argument";
var COMMAND_COMPLETION_EMPTY_QUERY = "";
var COMMAND_COMPLETION_FIRST_INDEX = 0;
var COMMAND_ARGUMENT_STEP = 1;
function workspaceCommandCompletionItems(commandLine, i18n, availability) {
  const context = commandNameCompletionContext(commandLine);
  if (context == null) {
    return [];
  }
  return workspaceCommandDescriptors().filter(
    (descriptor) => commandDescriptorAvailable(descriptor, availability) && descriptorMatchesQuery(descriptor, context.query)
  ).map((descriptor) => commandCompletionItem(descriptor, context, i18n));
}
function workspaceCommandLineCompletionItems(context) {
  const fileContext = editFileCompletionContext(context.commandLine);
  if (fileContext != null) {
    return workspaceFileCompletionItems(context.entries, fileContext);
  }
  const argumentContext = commandArgumentCompletionContext(context.commandLine);
  return argumentContext == null ? workspaceCommandCompletionItems(context.commandLine, context.i18n, context) : workspaceCommandArgumentCompletionItems(argumentContext);
}
function selectedWorkspaceCommandLineCompletionItem(context) {
  const items = workspaceCommandLineCompletionItems(context);
  return items[selectedWorkspaceCommandCompletionIndex(
    context.commandLine,
    items.length
  )];
}
function selectedWorkspaceCommandLineFileCompletion(context) {
  const fileContext = editFileCompletionContext(context.commandLine);
  if (fileContext == null) {
    return void 0;
  }
  const entries = workspaceFileCompletionEntries(context.entries, fileContext);
  const entry = entries[selectedWorkspaceCommandCompletionIndex(
    context.commandLine,
    entries.length
  )];
  return entry == null ? void 0 : {
    item: workspaceFileCompletionItem(entry, fileContext),
    entry
  };
}
function workspaceCommandLineCompletionPreviewForItem(item) {
  if (item.providerId !== VIM_COMMAND_PROVIDER_ID && item.providerId !== VIM_COMMAND_ARGUMENT_PROVIDER_ID) {
    return void 0;
  }
  const command = commandNameFromCompletionItem(item);
  return command == null ? void 0 : {
    id: `preview:${item.id}`,
    kind: INLINE_COMPLETION_PREVIEW_KIND.Documentation,
    title: workspaceCommandHelpTitle(command),
    lines: workspaceCommandHelpLines(command),
    providerId: item.providerId
  };
}
function selectedWorkspaceCommandCompletionIndex(commandLine, completionCount) {
  return Math.max(
    COMMAND_COMPLETION_FIRST_INDEX,
    Math.min(
      Math.max(COMMAND_COMPLETION_FIRST_INDEX, completionCount - 1),
      commandLine.selectedCompletionIndex
    )
  );
}
function commandCompletionItem(descriptor, context, i18n) {
  return {
    id: descriptor.id,
    label: descriptor.name,
    detail: commandCompletionDetail(descriptor, i18n),
    kind: INLINE_COMPLETION_ITEM_KIND.Command,
    providerId: VIM_COMMAND_PROVIDER_ID,
    previewCommandName: descriptor.name,
    replacement: {
      start: context.replacementStart,
      end: context.replacementEnd,
      text: commandCompletionReplacementText(descriptor)
    }
  };
}
function workspaceCommandArgumentCompletionItems(context) {
  return commandArgumentDescriptorsForContext(context).filter((descriptor) => commandArgumentDescriptorMatchesQuery(descriptor, context.query)).map((descriptor) => commandArgumentCompletionItem(descriptor, context));
}
function commandArgumentDescriptorsForContext(context) {
  return context.command === WorkspaceCommandNames.Help ? workspaceCommandDescriptors().map((descriptor) => ({
    id: `command-arg:help:${descriptor.name}`,
    commandName: WorkspaceCommandNames.Help,
    previewCommandName: descriptor.name,
    label: descriptor.name,
    detail: descriptor.detail,
    replacementText: descriptor.name,
    help: descriptor.help
  })) : workspaceCommandArgumentDescriptors(context.command);
}
function commandArgumentCompletionItem(descriptor, context) {
  return {
    id: descriptor.id,
    label: descriptor.label,
    detail: descriptor.detail,
    kind: INLINE_COMPLETION_ITEM_KIND.Documentation,
    providerId: VIM_COMMAND_ARGUMENT_PROVIDER_ID,
    previewCommandName: descriptor.previewCommandName ?? descriptor.commandName,
    replacement: {
      start: context.replacementStart,
      end: context.replacementEnd,
      text: descriptor.replacementText
    }
  };
}
function commandCompletionDetail(descriptor, i18n) {
  const detail = localizedCommandDetail(descriptor, i18n);
  return descriptor.aliases.length === 0 ? detail : `${detail} (${descriptor.aliases.join(", ")})`;
}
function localizedCommandDetail(descriptor, i18n) {
  return i18n?.t(descriptor.detailKey) ?? descriptor.detail;
}
function commandCompletionReplacementText(descriptor) {
  return commandAcceptsCompletionArgument(descriptor.name) ? `${descriptor.name} ` : descriptor.name;
}
function commandAcceptsCompletionArgument(name) {
  return name === WorkspaceCommandNames.Edit || name === WorkspaceCommandNames.TimeTravelDebugger || name === WorkspaceCommandNames.Strand || name === WorkspaceCommandNames.Braid || name === WorkspaceCommandNames.Help;
}
function commandDescriptorAvailable(descriptor, availability) {
  return descriptor.requiresOpenFile !== true || availability?.hasOpenFile !== false;
}
function descriptorMatchesQuery(descriptor, query) {
  const normalized = query.toLowerCase();
  return normalized === COMMAND_COMPLETION_EMPTY_QUERY || descriptor.name.startsWith(normalized) || descriptor.aliases.some((alias) => alias.startsWith(normalized));
}
function commandNameCompletionContext(commandLine) {
  const input = commandLine.input;
  const cursorIndex3 = Math.max(
    COMMAND_COMPLETION_FIRST_INDEX,
    Math.min(input.length, commandLine.cursorIndex)
  );
  const replacementStart = firstCommandNameIndex(input);
  const replacementEnd = commandNameEndIndex(input, replacementStart);
  if (cursorIndex3 < replacementStart || cursorIndex3 > replacementEnd) {
    return void 0;
  }
  const query = input.slice(replacementStart, cursorIndex3);
  return /\s/.test(query) ? void 0 : {
    query,
    replacementStart,
    replacementEnd
  };
}
function editFileCompletionContext(commandLine) {
  const input = commandLine.input;
  const cursorIndex3 = clampedCommandCursorIndex(commandLine);
  const commandStart = firstCommandNameIndex(input);
  const commandEnd = commandNameEndIndex(input, commandStart);
  const command = input.slice(commandStart, commandEnd);
  const replacementStart = commandArgumentStartIndex(input, commandEnd);
  const replacementEnd = commandArgumentEndIndex(input, replacementStart);
  if (!isEditCommand2(command) || replacementStart <= commandEnd || cursorIndex3 < replacementStart || cursorIndex3 > replacementEnd) {
    return void 0;
  }
  return {
    query: input.slice(replacementStart, cursorIndex3),
    replacementStart,
    replacementEnd
  };
}
function commandArgumentCompletionContext(commandLine) {
  const input = commandLine.input;
  const cursorIndex3 = clampedCommandCursorIndex(commandLine);
  const commandStart = firstCommandNameIndex(input);
  const commandEnd = commandNameEndIndex(input, commandStart);
  const command = input.slice(commandStart, commandEnd).toLowerCase();
  const replacementStart = commandArgumentStartIndex(input, commandEnd);
  const replacementEnd = commandArgumentEndIndex(input, replacementStart);
  if (!commandAcceptsCompletionArgument(command) || isEditCommand2(command) || replacementStart <= commandEnd || cursorIndex3 < replacementStart || cursorIndex3 > replacementEnd) {
    return void 0;
  }
  return {
    command,
    query: input.slice(replacementStart, cursorIndex3).toLowerCase(),
    replacementStart,
    replacementEnd
  };
}
function commandArgumentDescriptorMatchesQuery(descriptor, query) {
  return workspaceCompletionMatches(descriptor.label, query);
}
function isEditCommand2(command) {
  const normalized = command.toLowerCase();
  return normalized === WorkspaceCommandNames.Edit || normalized === WorkspaceCommandNames.EditAlias;
}
function commandNameFromCompletionItem(item) {
  if (item.providerId === VIM_COMMAND_PROVIDER_ID) {
    return item.previewCommandName;
  }
  if (item.providerId !== VIM_COMMAND_ARGUMENT_PROVIDER_ID) {
    return void 0;
  }
  return item.previewCommandName;
}
function commandArgumentStartIndex(input, commandEnd) {
  let index = commandEnd;
  while (index < input.length && /\s/.test(input[index] ?? "")) {
    index += COMMAND_ARGUMENT_STEP;
  }
  return index;
}
function commandArgumentEndIndex(input, argumentStart) {
  const rest = input.slice(argumentStart);
  const whitespaceIndex = rest.search(/\s/);
  return whitespaceIndex < 0 ? input.length : argumentStart + whitespaceIndex;
}
function clampedCommandCursorIndex(commandLine) {
  return Math.max(
    COMMAND_COMPLETION_FIRST_INDEX,
    Math.min(commandLine.input.length, commandLine.cursorIndex)
  );
}
function firstCommandNameIndex(input) {
  const match = /\S/.exec(input);
  return match?.index ?? input.length;
}
function commandNameEndIndex(input, start) {
  const rest = input.slice(start);
  const whitespaceIndex = rest.search(/\s/);
  return whitespaceIndex < 0 ? input.length : start + whitespaceIndex;
}

// src/app/workspace/command-completion-preview.ts
var WORKSPACE_FILE_PREVIEW_RESULT_KIND = Object.freeze({
  Loaded: "loaded",
  Unavailable: "unavailable"
});
var FILE_COMPLETION_PREVIEW_DEFAULT_MAX_LINES = 5;
var FILE_COMPLETION_PREVIEW_SOURCE_UNAVAILABLE = "Preview unavailable";
var FILE_COMPLETION_PREVIEW_DIRECTORY_UNAVAILABLE = "Directory preview unavailable";
var FILE_COMPLETION_PREVIEW_PARENT_UNAVAILABLE = "Parent directory preview unavailable";
var FILE_COMPLETION_PREVIEW_UNAVAILABLE_POSTURE = "unavailable";
var FILE_COMPLETION_PREVIEW_LOADED_POSTURE = "loaded";
function workspaceCommandLineCompletionPreview(context) {
  const completion = selectedWorkspaceCommandLineFileCompletion(context);
  if (completion == null) {
    return workspaceCommandLineCompletionPreviewForSelectedItem(context);
  }
  const { item, entry } = completion;
  if (entry.kind !== FileEntryKinds.File) {
    return unavailableFileCompletionPreview(
      item,
      unavailableFileCompletionReason(entry)
    );
  }
  const result = previewResultForEntry(context.filePreview, entry);
  if (result.kind === WORKSPACE_FILE_PREVIEW_RESULT_KIND.Unavailable) {
    return unavailableFileCompletionPreview(
      item,
      result.reason,
      result.evidencePosture
    );
  }
  return loadedFileCompletionPreview(item, result, context.maxPreviewLines);
}
function workspaceCommandLineCompletionPreviewForSelectedItem(context) {
  const selected = selectedWorkspaceCommandLineCompletionItem(context);
  return selected == null ? void 0 : workspaceCommandLineCompletionPreviewForItem(selected);
}
function selectedWorkspaceCommandLineFilePreviewSelection(context) {
  const completion = selectedWorkspaceCommandLineFileCompletion(context);
  return completion?.entry.kind === FileEntryKinds.File ? commandLineFilePreviewSelection(completion.entry) : void 0;
}
function workspaceEditorFilePreviewSource(editorFile) {
  return {
    loadFilePreview(filePath) {
      const file = editorFile.loadEditorFile(filePath);
      if (isMissingEditorFile(file) || !isLoadedEditorFile(file)) {
        return unavailableFilePreviewResult();
      }
      return {
        kind: WORKSPACE_FILE_PREVIEW_RESULT_KIND.Loaded,
        lines: file.lines,
        evidencePosture: FILE_COMPLETION_PREVIEW_LOADED_POSTURE
      };
    }
  };
}
function createWorkspaceCommandLineFilePreviewCmd(request) {
  return () => request.mapMessage({
    requestId: request.requestId,
    selection: request.selection,
    result: loadFilePreviewResult(
      request.previewSource,
      request.selection.filePath
    )
  });
}
function applyWorkspaceCommandLineFilePreviewResult(model, msg) {
  return commandLineFilePreviewResultMatchesLiveRequest(model, msg) ? {
    ...model,
    commandLineFilePreview: {
      ...msg.selection,
      result: msg.result
    },
    commandLineFilePreviewRequest: void 0
  } : model;
}
function clearWorkspaceCommandLineFilePreview(model) {
  return {
    ...model,
    commandLineFilePreview: void 0,
    commandLineFilePreviewRequest: void 0
  };
}
function commandLineFilePreviewSelection(entry) {
  return {
    identity: entry,
    filePath: entry.path
  };
}
function commandLineFilePreviewResultMatchesLiveRequest(model, msg) {
  return msg.requestId === model.commandLineFilePreviewRequestId && model.commandLineFilePreviewRequest?.identity === msg.selection.identity;
}
function previewResultForEntry(preview, entry) {
  return preview?.identity === entry ? preview.result : unavailableFilePreviewResult();
}
function loadFilePreviewResult(source, filePath) {
  if (source == null) {
    return unavailableFilePreviewResult();
  }
  try {
    return source.loadFilePreview(filePath);
  } catch {
    return unavailableFilePreviewResult();
  }
}
function unavailableFilePreviewResult() {
  return {
    kind: WORKSPACE_FILE_PREVIEW_RESULT_KIND.Unavailable,
    reason: FILE_COMPLETION_PREVIEW_SOURCE_UNAVAILABLE,
    evidencePosture: FILE_COMPLETION_PREVIEW_UNAVAILABLE_POSTURE
  };
}
function loadedFileCompletionPreview(item, result, maxLines) {
  return {
    id: `preview:${item.id}`,
    kind: INLINE_COMPLETION_PREVIEW_KIND.File,
    title: item.label,
    lines: boundedFilePreviewLines(result.lines, maxLines),
    providerId: WORKSPACE_FILE_PROVIDER_ID,
    evidencePosture: result.evidencePosture
  };
}
function unavailableFileCompletionPreview(item, reason, evidencePosture2 = FILE_COMPLETION_PREVIEW_UNAVAILABLE_POSTURE) {
  return {
    id: `preview:${item.id}`,
    kind: INLINE_COMPLETION_PREVIEW_KIND.Unavailable,
    title: item.label,
    lines: [reason],
    providerId: WORKSPACE_FILE_PROVIDER_ID,
    evidencePosture: evidencePosture2
  };
}
function unavailableFileCompletionReason(entry) {
  return entry.kind === FileEntryKinds.Parent ? FILE_COMPLETION_PREVIEW_PARENT_UNAVAILABLE : FILE_COMPLETION_PREVIEW_DIRECTORY_UNAVAILABLE;
}
function boundedFilePreviewLines(lines, maxLines) {
  const resolvedMaxLines = Math.max(
    0,
    Math.floor(maxLines ?? FILE_COMPLETION_PREVIEW_DEFAULT_MAX_LINES)
  );
  return lines.slice(0, resolvedMaxLines);
}

// src/app/workspace/command-line-validation.ts
var COMMAND_LINE_VALIDATION_EMPTY = "";
var COMMAND_LINE_VALIDATION_NO_WHITESPACE = -1;
var FORCE_QUIT_COMMAND_NAMES = Object.freeze([
  WorkspaceCommandNames.QuitBang,
  WorkspaceCommandNames.QuitBangAlias
]);
function validateWorkspaceCommandLineInput(model) {
  return commandLineInputInvalid(model.commandLine) ? invalidateWorkspaceCommandLine(model) : model;
}
function commandLineInputInvalid(commandLine) {
  if (!commandLine.active) {
    return false;
  }
  const token = commandLineToken(commandLine.input);
  return token == null ? false : commandTokenInvalid(token, workspaceCommandDescriptors());
}
function commandLineToken(input) {
  const trimmed = input.trimStart();
  if (trimmed.length === 0) {
    return void 0;
  }
  const commandEnd = trimmed.search(/\s/);
  return commandEnd === COMMAND_LINE_VALIDATION_NO_WHITESPACE ? { name: trimmed.toLowerCase(), hasArgument: false } : {
    name: trimmed.slice(0, commandEnd).toLowerCase(),
    hasArgument: trimmed.slice(commandEnd).trim() !== COMMAND_LINE_VALIDATION_EMPTY
  };
}
function commandTokenInvalid(token, descriptors) {
  return !commandTokenHasKnownPrefix(token, descriptors) || commandTokenHasInvalidArgument(token);
}
function commandTokenHasKnownPrefix(token, descriptors) {
  return commandTokenMatchesVisibleDescriptor(token, descriptors) || commandTokenMatchesHiddenCommand(token);
}
function commandTokenMatchesVisibleDescriptor(token, descriptors) {
  return descriptors.some(
    (descriptor) => commandDescriptorMatchesTokenPrefix(descriptor, token.name)
  );
}
function commandTokenMatchesHiddenCommand(token) {
  return FORCE_QUIT_COMMAND_NAMES.some((name) => name.startsWith(token.name));
}
function commandDescriptorMatchesTokenPrefix(descriptor, tokenName) {
  return descriptor.name.startsWith(tokenName) || descriptor.aliases.some((alias) => alias.startsWith(tokenName));
}
function commandTokenHasInvalidArgument(token) {
  return token.hasArgument && !commandTokenAcceptsArgument(token.name);
}
function commandTokenAcceptsArgument(name) {
  return name === WorkspaceCommandNames.Edit || name === WorkspaceCommandNames.EditAlias || name === WorkspaceCommandNames.TimeTravelDebugger || name === WorkspaceCommandNames.Strand || name === WorkspaceCommandNames.Braid || name === WorkspaceCommandNames.Help;
}

// src/app/workspace/workspace-model-query.ts
function workspaceHasOpenFile(model) {
  return model.editor != null;
}

// src/app/workspace/command-line-key-bindings.ts
var COMMAND_LINE_SINGLE_TEXT_KEY_LENGTH = 1;
var COMMAND_LINE_CURSOR_LEFT_DELTA = -1;
var COMMAND_LINE_CURSOR_RIGHT_DELTA = 1;
var COMMAND_LINE_COMPLETION_PREVIOUS_DELTA = -1;
var COMMAND_LINE_COMPLETION_NEXT_DELTA = 1;
var COMMAND_LINE_SPACE_TEXT = " ";
function updateCommandLineKey(msg, model, context) {
  return updateCommandLineOpenKey(msg, model) ?? updateActiveCommandLineKey(msg, model, context);
}
function updateCommandLineOpenKey(msg, model) {
  if (isCommandLineOpenKey(msg) && canOpenWorkspaceCommandLine(model)) {
    return [openWorkspaceCommandLine(model), []];
  }
  return void 0;
}
function updateActiveCommandLineKey(msg, model, context) {
  const result = model.commandLine?.active === true ? updateCommandLineCloseKey(msg, model) ?? updateCommandLineBackspaceKey(msg, model) ?? updateCommandLineCursorKey(msg, model) ?? updateCommandLineCompletionKey(msg, model, context) ?? updateCommandLineDispatchKey(msg, model, context) ?? updateCommandLineTextKey(msg, model) : void 0;
  return result == null ? void 0 : withCommandLineFilePreviewRefresh(result, context);
}
function updateCommandLineCloseKey(msg, model) {
  return msg.key === WorkspaceKeys.Escape ? [closeWorkspaceCommandLine(model), []] : void 0;
}
function updateCommandLineBackspaceKey(msg, model) {
  return msg.key === WorkspaceKeys.Backspace ? [
    validateWorkspaceCommandLineInput(
      backspaceWorkspaceCommandLineInput(model)
    ),
    []
  ] : void 0;
}
function updateCommandLineCursorKey(msg, model) {
  if (msg.key === WorkspaceKeys.ArrowLeft) {
    return [moveWorkspaceCommandLineCursor(model, COMMAND_LINE_CURSOR_LEFT_DELTA), []];
  }
  return msg.key === WorkspaceKeys.ArrowRight ? [moveWorkspaceCommandLineCursor(model, COMMAND_LINE_CURSOR_RIGHT_DELTA), []] : void 0;
}
function updateCommandLineCompletionKey(msg, model, context) {
  const completions = workspaceCommandLineCompletionItems({
    commandLine: model.commandLine,
    entries: cwdEntries(model),
    hasOpenFile: workspaceHasOpenFile(model)
  });
  if (isCommandLineCompletionPreviousKey(msg)) {
    return [
      moveWorkspaceCommandLineCompletion(
        model,
        COMMAND_LINE_COMPLETION_PREVIOUS_DELTA,
        completions.length
      ),
      []
    ];
  }
  if (isCommandLineCompletionNextKey(msg)) {
    return [
      moveWorkspaceCommandLineCompletion(
        model,
        COMMAND_LINE_COMPLETION_NEXT_DELTA,
        completions.length
      ),
      []
    ];
  }
  if (isCommandLineCompletionAcceptKey(msg)) {
    return acceptCommandLineCompletion(model);
  }
  if (isCommandLineCompletionCommitKey(msg)) {
    return commitCommandLineCompletion(model, context);
  }
  return void 0;
}
function acceptCommandLineCompletion(model) {
  const selected = selectedWorkspaceCommandLineCompletionItem({
    commandLine: model.commandLine,
    entries: cwdEntries(model),
    hasOpenFile: workspaceHasOpenFile(model)
  });
  return selected == null ? [model, []] : [replaceWorkspaceCommandLineInput(model, selected.replacement), []];
}
function commitCommandLineCompletion(model, context) {
  return openSelectedEditDirectoryCompletion(model, context) ?? acceptChangingCommandLineCompletion(model);
}
function openSelectedEditDirectoryCompletion(model, context) {
  const selected = selectedWorkspaceCommandLineFileCompletion({
    commandLine: model.commandLine,
    entries: cwdEntries(model),
    hasOpenFile: workspaceHasOpenFile(model)
  });
  if (selected == null || selected.entry.kind !== FileEntryKinds.Directory && selected.entry.kind !== FileEntryKinds.Parent) {
    return void 0;
  }
  return openWorkspaceFileEntry(
    clearEditCommandLineArgument(model, selected.item),
    selected.entry,
    context.nowMs,
    context.deps
  );
}
function clearEditCommandLineArgument(model, selected) {
  return replaceWorkspaceCommandLineInput(model, {
    ...selected.replacement,
    text: ""
  });
}
function acceptChangingCommandLineCompletion(model) {
  const selected = selectedWorkspaceCommandLineCompletionItem({
    commandLine: model.commandLine,
    entries: cwdEntries(model),
    hasOpenFile: workspaceHasOpenFile(model)
  });
  return selected != null && shouldAcceptChangingCommandLineCompletion(model, selected) ? [replaceWorkspaceCommandLineInput(model, selected.replacement), []] : void 0;
}
function shouldAcceptChangingCommandLineCompletion(model, selected) {
  return workspaceCommandLineReplacementChangesInput(model, selected.replacement) && !commandCompletionOnlyChangesCase(model, selected) && shouldAcceptCommandLineCompletionOnEnter(model, selected);
}
function commandCompletionOnlyChangesCase(model, selected) {
  if (selected.kind !== INLINE_COMPLETION_ITEM_KIND.Command) {
    return false;
  }
  const input = model.commandLine.input;
  const start = Math.max(
    0,
    Math.min(input.length, selected.replacement.start)
  );
  const end = Math.max(start, Math.min(input.length, selected.replacement.end));
  const current = input.slice(start, end);
  return current !== selected.replacement.text && current.toLowerCase() === selected.replacement.text.toLowerCase();
}
function shouldAcceptCommandLineCompletionOnEnter(model, selected) {
  return selected.kind !== INLINE_COMPLETION_ITEM_KIND.Command || selected.replacement.text.endsWith(COMMAND_LINE_SPACE_TEXT) || model.commandLine.input.trim().length > COMMAND_LINE_SINGLE_TEXT_KEY_LENGTH;
}
function updateCommandLineDispatchKey(msg, model, context) {
  return isCommandLineDispatchKey(msg) ? dispatchWorkspaceCommandLine(model, context) : void 0;
}
function updateCommandLineTextKey(msg, model) {
  const text = commandLineInputText(msg);
  return text == null ? [model, []] : [
    validateWorkspaceCommandLineInput(
      appendWorkspaceCommandLineInput(model, text)
    ),
    []
  ];
}
function withCommandLineFilePreviewRefresh(result, context) {
  const [model, commands] = result;
  if (!model.commandLine.active) {
    return [clearWorkspaceCommandLineFilePreview(model), commands];
  }
  const selection = selectedWorkspaceCommandLineFilePreviewSelection({
    commandLine: model.commandLine,
    entries: cwdEntries(model),
    hasOpenFile: workspaceHasOpenFile(model)
  });
  if (selection == null) {
    return [clearWorkspaceCommandLineFilePreview(model), commands];
  }
  return commandLineFilePreviewAlreadyRequested(model, selection) ? result : requestCommandLineFilePreview(model, commands, selection, context);
}
function commandLineFilePreviewAlreadyRequested(model, selection) {
  return model.commandLineFilePreview?.identity === selection.identity || model.commandLineFilePreviewRequest?.identity === selection.identity;
}
function requestCommandLineFilePreview(model, commands, selection, context) {
  const requestId = model.commandLineFilePreviewRequestId + 1;
  return [
    {
      ...model,
      commandLineFilePreview: void 0,
      commandLineFilePreviewRequestId: requestId,
      commandLineFilePreviewRequest: selection
    },
    [
      ...commands,
      createWorkspaceCommandLineFilePreviewCmd({
        requestId,
        selection,
        previewSource: workspaceEditorFilePreviewSource(
          context.deps.editorFile
        ),
        mapMessage: workspaceCommandLineFilePreviewMessage
      })
    ]
  ];
}
function isCommandLineOpenKey(msg) {
  return !msg.ctrl && !msg.alt && msg.key === WorkspaceKeys.Colon;
}
function isCommandLineDispatchKey(msg) {
  return !msg.ctrl && !msg.alt && (msg.key === WorkspaceKeys.Enter || msg.key === WorkspaceKeys.Return);
}
function isCommandLineCompletionPreviousKey(msg) {
  return !msg.ctrl && !msg.alt && msg.key === WorkspaceKeys.ArrowUp;
}
function isCommandLineCompletionNextKey(msg) {
  return !msg.ctrl && !msg.alt && msg.key === WorkspaceKeys.ArrowDown;
}
function isCommandLineCompletionAcceptKey(msg) {
  return !msg.ctrl && !msg.alt && msg.key === WorkspaceKeys.Tab;
}
function isCommandLineCompletionCommitKey(msg) {
  return isCommandLineDispatchKey(msg);
}
function commandLineInputText(msg) {
  if (!msg.ctrl && !msg.alt && msg.key === WorkspaceKeys.Space) {
    return COMMAND_LINE_SPACE_TEXT;
  }
  return msg.ctrl || msg.alt || msg.key.length !== COMMAND_LINE_SINGLE_TEXT_KEY_LENGTH ? void 0 : msg.key;
}

// src/ui/workspace-render.ts
var SELECTED_ROW_PREFIX = "\u203A ";
var TREE_INDENT = "  ";
var UNSELECTED_ROW_PREFIX = TREE_INDENT;
function fitBlock(text, width, height) {
  const rawLines = text.split("\n");
  const lines = [];
  for (let i = 0; i < height; i += 1) {
    const line = rawLines[i] ?? "";
    lines.push(fitLine(line, width));
  }
  return lines.join("\n");
}
function formatGraftOutlineLine(item, options) {
  const prefix = options.selected ? SELECTED_ROW_PREFIX : UNSELECTED_ROW_PREFIX;
  return `${prefix}${item.kind} ${item.name} \xB7 ${String(item.startLine)}`;
}
var TREE_PREFIX_CELLS = 2;
var TREE_INDENT_CELLS = TREE_INDENT.length;
var TREE_DISCLOSURE_CELLS = 2;
var ROOT_DEPTH2 = 0;
function fileTreeNameColumn(entry, depth = ROOT_DEPTH2) {
  return TREE_PREFIX_CELLS + depth * TREE_INDENT_CELLS + (entry.kind === FileEntryKinds.Directory ? TREE_DISCLOSURE_CELLS : 0);
}
var TREE_PARENT_LABEL = "../";
var DISCLOSURE_GAP = " ";
var DIRECTORY_SUFFIX = "/";
var DISCLOSURE_OPEN = "\u25BE";
var DISCLOSURE_CLOSED = "\u25B8";
function formatTreeLine(entry, options) {
  const prefix = options.selected ? SELECTED_ROW_PREFIX : UNSELECTED_ROW_PREFIX;
  if (entry.kind === FileEntryKinds.Parent) {
    return `${prefix}${TREE_PARENT_LABEL}`;
  }
  if (entry.kind === FileEntryKinds.Directory) {
    const disclosure = options.expanded ? DISCLOSURE_OPEN : DISCLOSURE_CLOSED;
    return `${prefix}${TREE_INDENT.repeat(options.depth ?? ROOT_DEPTH2)}${disclosure}${DISCLOSURE_GAP}${entry.name}${DIRECTORY_SUFFIX}`;
  }
  return `${prefix}${TREE_INDENT.repeat(options.depth ?? ROOT_DEPTH2)}${entry.name}`;
}
function graftOutlineScroll(selectedIndex, total, visible) {
  if (total <= visible) {
    return 0;
  }
  const half = Math.floor(visible / 2);
  const candidate = Math.max(0, selectedIndex - half);
  return Math.min(candidate, total - visible);
}
function graftVisibleOutlineRows(bodyHeight, innerPad, metaRows, changeRows) {
  const innerHeight = Math.max(1, bodyHeight - innerPad * 2);
  return Math.max(1, innerHeight - metaRows - changeRows);
}

// src/ports/graft-projection-lanes.ts
var EDICT_CORE_TITLE = "edict core";
var EDICT_CORE_DIGEST_LABEL = "core digest";
var ECHO_TARGET_IR_TITLE = "echo target ir";
var ECHO_TARGET_IR_DOMAIN_LABEL = "domain";
var ECHO_TARGET_IR_TARGET_LABEL = "target";
var ECHO_TARGET_IR_PROFILE_LABEL = "target profile";
var ECHO_TARGET_IR_DIGEST_LABEL = "target ir digest";
var PROJECTION_TITLE_ROWS = 1;
var PROJECTION_STATE_ROWS = 1;
var PROJECTION_DIGEST_ROWS = 1;
function graftProjectionPanelLanes(source) {
  if (source.projectionLanes != null) {
    return source.projectionLanes;
  }
  return [
    ...edictCorePanelLane(source),
    ...echoTargetIrPanelLane(source)
  ];
}
function graftProjectionPanelLaneRowCount(lane) {
  return PROJECTION_TITLE_ROWS + PROJECTION_STATE_ROWS + (lane.digest == null ? 0 : PROJECTION_DIGEST_ROWS) + lane.metadata.length + lane.summaryLines.length;
}
function edictCorePanelLane(source) {
  const projection = source.edictCoreProjection;
  if (projection == null) {
    return [];
  }
  return [{
    title: EDICT_CORE_TITLE,
    state: projection.state,
    metadata: [],
    summaryLines: projection.summaryLines,
    ...source.edictCoreReviewPayload == null ? {} : { reviewPayload: source.edictCoreReviewPayload },
    ...projection.digest == null ? {} : { digest: projectionDigest(EDICT_CORE_DIGEST_LABEL, projection.digest) }
  }];
}
function echoTargetIrPanelLane(source) {
  const projection = source.echoTargetIrProjection;
  if (projection == null) {
    return [];
  }
  return [{
    title: ECHO_TARGET_IR_TITLE,
    state: projection.state,
    metadata: echoTargetIrMetadata(projection),
    summaryLines: projection.summaryLines,
    ...source.echoTargetIrReviewPayload == null ? {} : { reviewPayload: source.echoTargetIrReviewPayload },
    ...projection.digest == null ? {} : { digest: projectionDigest(ECHO_TARGET_IR_DIGEST_LABEL, projection.digest) }
  }];
}
function projectionDigest(label, value) {
  return { label, value };
}
function echoTargetIrMetadata(projection) {
  return [
    ...projectionMetadata(ECHO_TARGET_IR_DOMAIN_LABEL, projection.domain),
    ...projectionMetadata(ECHO_TARGET_IR_TARGET_LABEL, projection.targetCoordinate),
    ...projectionMetadata(ECHO_TARGET_IR_PROFILE_LABEL, projection.targetProfileDigest)
  ];
}
function projectionMetadata(label, value) {
  return value == null ? [] : [{ label, value }];
}

// src/ports/graft-review-payload-limits.ts
var REVIEW_PAYLOAD_DEPTH_LIMIT = 4;
var REVIEW_PAYLOAD_ENTRY_LIMIT = 4;
var REVIEW_PAYLOAD_OBJECT_KEY_SCAN_LIMIT = 64;

// src/ui/projection-review-payload.ts
var REVIEW_PAYLOAD_HEADER = "review payload:";
var REVIEW_PAYLOAD_ROW_LIMIT = 12;
var REVIEW_PAYLOAD_SCALAR_TEXT = 120;
var REVIEW_PAYLOAD_STRING_RAW_TEXT = 96;
var REVIEW_PAYLOAD_KEY_RAW_TEXT = 96;
var REVIEW_PAYLOAD_ACCESSOR_OMITTED_TEXT = "review payload accessor omitted by viewer bounds";
var INDENT_STEP = 2;
var OBJECT_HAS_OWN = Object.prototype.hasOwnProperty;
function projectionReviewPayloadLines(payload) {
  const state = { rows: [], truncated: false };
  appendJsonValue(payload, 0, 0, state);
  return [
    REVIEW_PAYLOAD_HEADER,
    ...state.rows,
    ...state.truncated ? [`[review payload truncated at ${String(REVIEW_PAYLOAD_ROW_LIMIT)} rows]`] : []
  ];
}
function projectionReviewPayloadLineCount(payload) {
  return projectionReviewPayloadLines(payload).length;
}
function appendJsonValue(value, depth, indent, state) {
  if (isJsonArray(value)) {
    appendJsonArray(value, depth, indent, state);
    return;
  }
  if (isJsonObject(value)) {
    appendJsonObject(value, depth, indent, state);
    return;
  }
  appendLine(`${indentText(indent)}${formatScalar(value)}`, state);
}
function appendJsonObject(value, depth, indent, state) {
  appendJsonObjectBlock(value, depth, indent, indentText(indent), state);
}
function appendJsonObjectBlock(value, depth, indent, prefix, state) {
  if (depth >= REVIEW_PAYLOAD_DEPTH_LIMIT) {
    appendLine(`${prefix}{...}`, state);
    return;
  }
  appendLine(`${prefix}{`, state);
  appendJsonObjectEntries(value, depth + 1, indent + INDENT_STEP, state);
  appendLine(`${indentText(indent)}}`, state);
}
function appendJsonProperty(key, value, depth, indent, state) {
  const prefix = `${indentText(indent)}${formatJsonKey(key)}: `;
  if (value === void 0) {
    appendLine(`${prefix}null`, state);
    return;
  }
  if (isJsonArray(value)) {
    appendJsonArrayBlock(value, depth, indent, prefix, state);
    return;
  }
  if (isJsonObject(value)) {
    appendJsonObjectBlock(value, depth, indent, prefix, state);
    return;
  }
  appendLine(`${prefix}${formatScalar(value)}`, state);
}
function appendJsonArray(value, depth, indent, state) {
  appendJsonArrayBlock(value, depth, indent, indentText(indent), state);
}
function appendJsonArrayBlock(value, depth, indent, prefix, state) {
  if (depth >= REVIEW_PAYLOAD_DEPTH_LIMIT) {
    appendLine(`${prefix}[...]`, state);
    return;
  }
  appendLine(`${prefix}[`, state);
  appendJsonArrayEntries(value, depth + 1, indent + INDENT_STEP, state);
  appendLine(`${indentText(indent)}]`, state);
}
function appendJsonArrayEntries(value, depth, indent, state) {
  const visibleItemCount = Math.min(value.length, REVIEW_PAYLOAD_ENTRY_LIMIT);
  for (let index = 0; index < visibleItemCount; index += 1) {
    if (state.truncated) {
      return;
    }
    appendJsonValue(reviewPayloadArrayItem(value, index), depth, indent, state);
  }
  appendOmittedLine(value.length - visibleItemCount, "items", indent, state);
}
function appendJsonObjectEntries(value, depth, indent, state) {
  const keys = reviewPayloadObjectKeys(value);
  for (const key of keys.visibleKeys) {
    if (state.truncated) {
      return;
    }
    appendJsonProperty(key, reviewPayloadObjectValue(value, key), depth, indent, state);
  }
  appendOmittedEntriesLine(keys, indent, state);
}
function reviewPayloadObjectValue(value, key) {
  const descriptor = Object.getOwnPropertyDescriptor(value, key);
  if (descriptor == null) {
    return void 0;
  }
  return "value" in descriptor ? descriptor.value : REVIEW_PAYLOAD_ACCESSOR_OMITTED_TEXT;
}
function reviewPayloadArrayItem(value, index) {
  const descriptor = Object.getOwnPropertyDescriptor(value, String(index));
  if (descriptor == null || !("value" in descriptor)) {
    return REVIEW_PAYLOAD_ACCESSOR_OMITTED_TEXT;
  }
  return descriptor.value;
}
function reviewPayloadObjectKeys(value) {
  const keys = [];
  let omittedIsLowerBound = false;
  let examinedKeyCount = 0;
  for (const key in value) {
    const isOwnKey = OBJECT_HAS_OWN.call(value, key);
    if (examinedKeyCount >= REVIEW_PAYLOAD_OBJECT_KEY_SCAN_LIMIT) {
      omittedIsLowerBound = isOwnKey;
      break;
    }
    examinedKeyCount += 1;
    if (!isOwnKey) {
      continue;
    }
    keys.push(key);
  }
  keys.sort();
  const visibleKeys = keys.slice(0, REVIEW_PAYLOAD_ENTRY_LIMIT);
  return {
    visibleKeys,
    omittedCount: keys.length - visibleKeys.length + (omittedIsLowerBound ? 1 : 0),
    omittedIsLowerBound
  };
}
function appendOmittedLine(omittedCount, noun, indent, state) {
  if (omittedCount > 0) {
    appendLine(`${indentText(indent)}... ${String(omittedCount)} more ${noun}`, state);
  }
}
function appendOmittedEntriesLine(keys, indent, state) {
  if (keys.omittedCount === 0) {
    return;
  }
  const count = keys.omittedIsLowerBound ? `at least ${String(keys.omittedCount)}` : String(keys.omittedCount);
  appendLine(`${indentText(indent)}... ${count} more entries`, state);
}
function appendLine(line, state) {
  if (state.rows.length >= REVIEW_PAYLOAD_ROW_LIMIT) {
    state.truncated = true;
    return;
  }
  state.rows.push(limitReviewText(line));
}
function formatScalar(value) {
  return typeof value === "string" ? limitReviewText(JSON.stringify(limitReviewString(value))) : limitReviewText(String(value));
}
function limitReviewString(value) {
  return value.length <= REVIEW_PAYLOAD_STRING_RAW_TEXT ? value : `${value.slice(0, REVIEW_PAYLOAD_STRING_RAW_TEXT)}...`;
}
function formatJsonKey(key) {
  return JSON.stringify(limitReviewKey(key));
}
function limitReviewKey(key) {
  return key.length <= REVIEW_PAYLOAD_KEY_RAW_TEXT ? key : `${key.slice(0, REVIEW_PAYLOAD_KEY_RAW_TEXT)}...`;
}
function limitReviewText(value) {
  return value.length <= REVIEW_PAYLOAD_SCALAR_TEXT ? value : `${value.slice(0, REVIEW_PAYLOAD_SCALAR_TEXT)}...`;
}
function indentText(indent) {
  return " ".repeat(indent);
}
function isJsonArray(value) {
  return Array.isArray(value);
}
function isJsonObject(value) {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

// src/app/workspace/graft-drawer.ts
var GRAFT_BASE_META_ROWS = 7;
var GRAFT_RECEIPT_BASE_ROWS = 3;
var GRAFT_RECEIPT_REASON_ROWS = 1;
var GRAFT_RECEIPT_PAYLOAD_ROWS = 3;
var GRAFT_RECEIPT_OMITTED_ROW = 1;
var GRAFT_CHANGE_ROWS = 5;
function updateGraftDrawerFromKey(msg, model, beginGraftRefresh2) {
  if (isWorkspaceRefreshKey(msg)) {
    return beginGraftRefresh2(model, { force: true });
  }
  const graftInfo = model.graftInfo;
  if (graftInfo == null) {
    return [model, []];
  }
  if (msg.key === WorkspaceKeys.Space) {
    return [toggleProjectionReviewPayload(model, graftInfo), []];
  }
  if (graftInfo.outlineItems.length === 0) {
    return [model, []];
  }
  const selectedIndex = updateGraftSelectionIndex(msg, model, graftInfo.outlineItems.length);
  if (selectedIndex != null) {
    return [{ ...model, graftSelectedIndex: selectedIndex }, []];
  }
  return msg.key === WorkspaceKeys.Enter && model.editor != null ? focusSelectedGraftItem(model) : [model, []];
}
function updateGraftSelectionIndex(msg, model, outlineLength) {
  if (isWorkspaceDownKey(msg)) {
    return clampIndex(model.graftSelectedIndex + 1, outlineLength);
  }
  if (isWorkspaceUpKey(msg)) {
    return clampIndex(model.graftSelectedIndex - 1, outlineLength);
  }
  return updateGraftPageSelectionIndex(msg, model, outlineLength);
}
function updateGraftPageSelectionIndex(msg, model, outlineLength) {
  const visible = graftVisibleOutlineRows(
    workspaceBodyHeight(model),
    DRAWER_INNER_PAD,
    graftMetaRows(model),
    GRAFT_CHANGE_ROWS
  );
  if (msg.key === WorkspaceKeys.PageUp) {
    return clampIndex(model.graftSelectedIndex - visible, outlineLength);
  }
  if (msg.key === WorkspaceKeys.PageDown) {
    return clampIndex(model.graftSelectedIndex + visible, outlineLength);
  }
  return updateGraftExtremeSelectionIndex(msg, outlineLength);
}
function updateGraftExtremeSelectionIndex(msg, outlineLength) {
  if (isPlainGraftEdgeKey(msg)) {
    return 0;
  }
  if (isShiftGraftEdgeKey(msg)) {
    return outlineLength - 1;
  }
  return void 0;
}
function isPlainGraftEdgeKey(msg) {
  return !msg.ctrl && !msg.alt && !msg.shift && msg.key === WorkspaceKeys.G;
}
function isShiftGraftEdgeKey(msg) {
  return !msg.ctrl && !msg.alt && msg.shift && msg.key === WorkspaceKeys.G;
}
function toggleProjectionReviewPayload(model, source) {
  return {
    ...model,
    expandedProjectionLaneIndex: nextProjectionReviewPayloadIndex(
      graftProjectionPanelLanes(source),
      model.expandedProjectionLaneIndex
    )
  };
}
function nextProjectionReviewPayloadIndex(lanes, currentIndex) {
  const indices = lanes.flatMap((lane, index) => lane.reviewPayload == null ? [] : [index]);
  if (currentIndex == null) {
    return indices[0];
  }
  const offset = indices.indexOf(currentIndex);
  if (offset < 0) {
    return indices[0];
  }
  return offset >= 0 && offset < indices.length - 1 ? indices[offset + 1] : void 0;
}
function graftMetaRows(model) {
  const info = model.graftInfo;
  const receipt = info?.obstructionReceipt;
  return GRAFT_BASE_META_ROWS + (info == null ? 0 : projectionLaneRowCount(info, model.expandedProjectionLaneIndex)) + (receipt == null ? 0 : GRAFT_RECEIPT_BASE_ROWS + (receipt.reasonKind == null ? 0 : GRAFT_RECEIPT_REASON_ROWS) + receiptPayloadRowCount(receipt.reasonPayload));
}
function projectionLaneRowCount(source, expandedProjectionLaneIndex) {
  return graftProjectionPanelLanes(source).reduce((sum, lane, index) => sum + expandedProjectionLaneRowCount(lane, index, expandedProjectionLaneIndex), 0);
}
function expandedProjectionLaneRowCount(lane, index, expandedProjectionLaneIndex) {
  return graftProjectionPanelLaneRowCount(lane) + (expandedProjectionLaneIndex === index && lane.reviewPayload != null ? projectionReviewPayloadLineCount(lane.reviewPayload) : 0);
}
function receiptPayloadRowCount(payload) {
  if (payload == null) {
    return 0;
  }
  const entryCount = Object.keys(payload).length;
  if (entryCount === 0) {
    return 1;
  }
  return Math.min(entryCount, GRAFT_RECEIPT_PAYLOAD_ROWS) + (entryCount > GRAFT_RECEIPT_PAYLOAD_ROWS ? GRAFT_RECEIPT_OMITTED_ROW : 0);
}
function focusSelectedGraftItem(model) {
  const selected = model.graftInfo?.outlineItems[model.graftSelectedIndex];
  if (selected == null || model.editor == null) {
    return [model, []];
  }
  const viewport2 = editorViewport(model);
  const editor = ensureEditorVisible({
    ...model.editor,
    cursorRow: Math.max(0, selected.startLine - 1),
    cursorCol: 0
  }, viewport2.width, viewport2.height);
  return [
    withFocusPane({
      ...model,
      editor,
      fileSearchEditing: false
    }, FocusPanes.Editor),
    []
  ];
}

// src/ui/jedit-theme.ts
var JEDIT_TEXT_MODIFIER = {
  Bold: "bold",
  Dim: "dim",
  Italic: "italic",
  Inverse: "inverse",
  Underline: "underline",
  CurlyUnderline: "curly-underline",
  DottedUnderline: "dotted-underline",
  DashedUnderline: "dashed-underline",
  Strikethrough: "strikethrough"
};
var JEDIT_COLOR_EFFECT = {
  Solid: /* @__PURE__ */ Symbol("jedit.theme.color-effect.solid"),
  Transition: /* @__PURE__ */ Symbol("jedit.theme.color-effect.transition")
};
var JEDIT_EASING = {
  Linear: /* @__PURE__ */ Symbol("jedit.theme.easing.linear"),
  EaseIn: /* @__PURE__ */ Symbol("jedit.theme.easing.ease-in"),
  EaseOut: /* @__PURE__ */ Symbol("jedit.theme.easing.ease-out"),
  EaseInOut: /* @__PURE__ */ Symbol("jedit.theme.easing.ease-in-out")
};
var JEDIT_THEME_MODE = {
  Dark: "dark",
  Light: "light"
};
var JEDIT_THEME_VARIANT_SOURCE = {
  Authored: "authored",
  Generated: "generated"
};
var JEDIT_SOURCE_TOKEN = {
  Comment: /* @__PURE__ */ Symbol("jedit.theme.source.comment"),
  Function: /* @__PURE__ */ Symbol("jedit.theme.source.function"),
  Keyword: /* @__PURE__ */ Symbol("jedit.theme.source.keyword"),
  Number: /* @__PURE__ */ Symbol("jedit.theme.source.number"),
  Operator: /* @__PURE__ */ Symbol("jedit.theme.source.operator"),
  Property: /* @__PURE__ */ Symbol("jedit.theme.source.property"),
  Punctuation: /* @__PURE__ */ Symbol("jedit.theme.source.punctuation"),
  String: /* @__PURE__ */ Symbol("jedit.theme.source.string"),
  Type: /* @__PURE__ */ Symbol("jedit.theme.source.type"),
  Variable: /* @__PURE__ */ Symbol("jedit.theme.source.variable")
};
var JEDIT_MARKDOWN_TOKEN = {
  Body: /* @__PURE__ */ Symbol("jedit.theme.markdown.body"),
  HeadingStrong: /* @__PURE__ */ Symbol("jedit.theme.markdown.heading-strong"),
  Heading: /* @__PURE__ */ Symbol("jedit.theme.markdown.heading"),
  HeadingSoft: /* @__PURE__ */ Symbol("jedit.theme.markdown.heading-soft"),
  ListMarker: /* @__PURE__ */ Symbol("jedit.theme.markdown.list-marker"),
  QuoteMarker: /* @__PURE__ */ Symbol("jedit.theme.markdown.quote-marker"),
  QuoteText: /* @__PURE__ */ Symbol("jedit.theme.markdown.quote-text"),
  Code: /* @__PURE__ */ Symbol("jedit.theme.markdown.code"),
  InlineCode: /* @__PURE__ */ Symbol("jedit.theme.markdown.inline-code"),
  Rule: /* @__PURE__ */ Symbol("jedit.theme.markdown.rule")
};

// src/ui/oklch.ts
var LINEAR_RGB_TO_CONE = [
  [0.4122214708, 0.5363325363, 0.0514459929],
  [0.2119034982, 0.6806995451, 0.1073969566],
  [0.0883024619, 0.2817188376, 0.6299787005]
];
var CONE_TO_OKLAB = [
  [0.2104542553, 0.793617785, -0.0040720468],
  [1.9779984951, -2.428592205, 0.4505937099],
  [0.0259040371, 0.7827717662, -0.808675766]
];
var OKLAB_TO_CONE = [
  [1, 0.3963377774, 0.2158037573],
  [1, -0.1055613458, -0.0638541728],
  [1, -0.0894841775, -1.291485548]
];
var CONE_TO_LINEAR_RGB = [
  [4.0767416621, -3.3077115913, 0.2309699292],
  [-1.2684380046, 2.6097574011, -0.3413193965],
  [-0.0041960863, -0.7034186147, 1.707614701]
];
function transform(matrix, input) {
  return [
    dot(matrix[0], input),
    dot(matrix[1], input),
    dot(matrix[2], input)
  ];
}
function dot(row, input) {
  return row[0] * input[0] + row[1] * input[1] + row[2] * input[2];
}
var SRGB_MAX = 255;
var GAMMA_THRESHOLD_ENCODED = 0.04045;
var GAMMA_THRESHOLD_LINEAR = 31308e-7;
var GAMMA_LINEAR_SLOPE = 12.92;
var GAMMA_OFFSET = 0.055;
var GAMMA_SCALE = 1.055;
var GAMMA_EXPONENT = 2.4;
var GAMMA_INVERSE_EXPONENT = 1 / 2.4;
var CUBE = 3;
var DEGREES_PER_TURN = 360;
var HALF_TURN = 180;
var ZERO = 0;
var ONE = 1;
function toLinear(channel) {
  const ratio = channel / SRGB_MAX;
  return ratio <= GAMMA_THRESHOLD_ENCODED ? ratio / GAMMA_LINEAR_SLOPE : Math.pow((ratio + GAMMA_OFFSET) / GAMMA_SCALE, GAMMA_EXPONENT);
}
function toEncoded(linear) {
  const clamped = Math.min(ONE, Math.max(ZERO, linear));
  const ratio = clamped <= GAMMA_THRESHOLD_LINEAR ? clamped * GAMMA_LINEAR_SLOPE : GAMMA_SCALE * Math.pow(clamped, GAMMA_INVERSE_EXPONENT) - GAMMA_OFFSET;
  return Math.round(ratio * SRGB_MAX);
}
function rgbToOklch(rgb2) {
  const linear = [toLinear(rgb2[0]), toLinear(rgb2[1]), toLinear(rgb2[2])];
  const cone = transform(LINEAR_RGB_TO_CONE, linear);
  const compressed = [Math.cbrt(cone[0]), Math.cbrt(cone[1]), Math.cbrt(cone[2])];
  const [lightness, greenRed, blueYellow] = transform(CONE_TO_OKLAB, compressed);
  const hue = Math.atan2(blueYellow, greenRed) * DEGREES_PER_TURN / (2 * Math.PI);
  return {
    lightness,
    chroma: Math.hypot(greenRed, blueYellow),
    hue: hue < ZERO ? hue + DEGREES_PER_TURN : hue
  };
}
function oklchToRgb(color2) {
  const radians = color2.hue * 2 * Math.PI / DEGREES_PER_TURN;
  const greenRed = color2.chroma * Math.cos(radians);
  const blueYellow = color2.chroma * Math.sin(radians);
  const compressed = transform(OKLAB_TO_CONE, [color2.lightness, greenRed, blueYellow]);
  const cone = [compressed[0] ** CUBE, compressed[1] ** CUBE, compressed[2] ** CUBE];
  const linear = transform(CONE_TO_LINEAR_RGB, cone);
  return [toEncoded(linear[0]), toEncoded(linear[1]), toEncoded(linear[2])];
}
function mixHue(from, to, amount) {
  const forward = ((to - from) % DEGREES_PER_TURN + DEGREES_PER_TURN) % DEGREES_PER_TURN;
  const delta = forward > HALF_TURN ? forward - DEGREES_PER_TURN : forward;
  const mixed = (from + delta * amount) % DEGREES_PER_TURN;
  return mixed < ZERO ? mixed + DEGREES_PER_TURN : mixed;
}

// src/ui/theme-contrast.ts
var COLOR_CHANNEL_MAX = 255;
var MIN_SURFACE_TEXT_CONTRAST_RATIO = 4.5;
var MIN_ACCENT_CONTRAST_RATIO = 3;
var CONTRAST_LIGHTNESS_STEP = 0.02;
var MAX_CONTRAST_STEPS = 60;
var CONTRAST_LUMINANCE_OFFSET = 0.05;
var SRGB_LINEAR_THRESHOLD = 0.04045;
var SRGB_LINEAR_DIVISOR = 12.92;
var SRGB_OFFSET = 0.055;
var SRGB_SCALE = 1.055;
var SRGB_EXPONENT = 2.4;
var LUMINANCE_RED_WEIGHT = 0.2126;
var LUMINANCE_GREEN_WEIGHT = 0.7152;
var LUMINANCE_BLUE_WEIGHT = 0.0722;
var LIGHTNESS_FLOOR = 0;
var LIGHTNESS_CEILING = 1;
var DARKER = -1;
var LIGHTER = 1;
function contrastAdjustedPalette(palette) {
  const surfaces = [palette.surface, palette.surfaceRaised, palette.surfaceMuted];
  return {
    ink: legibleOn(palette.ink, surfaces, MIN_SURFACE_TEXT_CONTRAST_RATIO),
    muted: legibleOn(palette.muted, surfaces, MIN_ACCENT_CONTRAST_RATIO),
    accent: legibleOn(palette.accent, surfaces, MIN_ACCENT_CONTRAST_RATIO),
    info: legibleOn(palette.info, surfaces, MIN_ACCENT_CONTRAST_RATIO),
    warning: legibleOn(palette.warning, surfaces, MIN_ACCENT_CONTRAST_RATIO),
    success: legibleOn(palette.success, surfaces, MIN_ACCENT_CONTRAST_RATIO),
    surface: palette.surface,
    surfaceRaised: palette.surfaceRaised,
    surfaceMuted: palette.surfaceMuted
  };
}
function legibleOn(color2, backgrounds, minContrastRatio) {
  const origin = rgbToOklch(color2);
  if (passesContrast(color2, backgrounds, minContrastRatio)) {
    return color2;
  }
  for (let step = 1; step <= MAX_CONTRAST_STEPS; step += 1) {
    const offset = step * CONTRAST_LIGHTNESS_STEP;
    const nearer = nearestPassing(origin, offset, backgrounds, minContrastRatio);
    if (nearer != null) {
      return nearer;
    }
  }
  return furthestFrom(origin, backgrounds);
}
function nearestPassing(origin, offset, backgrounds, minContrastRatio) {
  for (const direction of [DARKER, LIGHTER]) {
    const lightness = clampLightness(origin.lightness + direction * offset);
    const rgb2 = oklchToRgb({ ...origin, lightness });
    if (passesContrast(rgb2, backgrounds, minContrastRatio)) {
      return rgb2;
    }
  }
  return void 0;
}
function furthestFrom(origin, backgrounds) {
  const darkest = oklchToRgb({ ...origin, lightness: LIGHTNESS_FLOOR });
  const lightest = oklchToRgb({ ...origin, lightness: LIGHTNESS_CEILING });
  return worstContrast(darkest, backgrounds) >= worstContrast(lightest, backgrounds) ? darkest : lightest;
}
function worstContrast(color2, backgrounds) {
  return backgrounds.reduce(
    (worst, background) => Math.min(worst, contrastRatio(color2, background)),
    Number.POSITIVE_INFINITY
  );
}
function clampLightness(value) {
  return Math.min(LIGHTNESS_CEILING, Math.max(LIGHTNESS_FLOOR, value));
}
function passesContrast(color2, backgrounds, minContrastRatio) {
  return backgrounds.every(
    (background) => contrastRatio(color2, background) >= minContrastRatio
  );
}
function contrastRatio(foreground, background) {
  const foregroundLuminance = relativeLuminance(foreground);
  const backgroundLuminance = relativeLuminance(background);
  const lighter = Math.max(foregroundLuminance, backgroundLuminance);
  const darker = Math.min(foregroundLuminance, backgroundLuminance);
  return (lighter + CONTRAST_LUMINANCE_OFFSET) / (darker + CONTRAST_LUMINANCE_OFFSET);
}
function relativeLuminance(color2) {
  const red = linearizedColorChannel(color2[0]);
  const green = linearizedColorChannel(color2[1]);
  const blue = linearizedColorChannel(color2[2]);
  return red * LUMINANCE_RED_WEIGHT + green * LUMINANCE_GREEN_WEIGHT + blue * LUMINANCE_BLUE_WEIGHT;
}
function linearizedColorChannel(channel) {
  const normalized = channel / COLOR_CHANNEL_MAX;
  return normalized <= SRGB_LINEAR_THRESHOLD ? normalized / SRGB_LINEAR_DIVISOR : ((normalized + SRGB_OFFSET) / SRGB_SCALE) ** SRGB_EXPONENT;
}

// src/ui/filled-selection-token.ts
var MIN_SELECTION_CONTRAST = 4.5;
var HEX_RADIX = 16;
var HEX_PAIR_WIDTH = 2;
function filledSelectionToken(theme) {
  const background = theme.cursor.normal.bgRGB;
  const foreground = theme.surface.workspace.bgRGB;
  const fgRGB = background == null || foreground == null ? theme.cursor.normal.fgRGB : legibleOn(foreground, [background], MIN_SELECTION_CONTRAST);
  const fg = fgRGB == null ? theme.cursor.normal.fg : `#${fgRGB.map((channel) => channel.toString(HEX_RADIX).padStart(HEX_PAIR_WIDTH, "0")).join("")}`;
  return { ...theme.cursor.normal, fg, fgRGB, modifiers: [JEDIT_TEXT_MODIFIER.Bold] };
}

// src/ui/filepath-display.ts
var PARENT_SEGMENT = "..";
var ROOT_DISPLAY = ".";
function displayFilepath(path, options) {
  if (options.filepathStyle === FILEPATH_STYLE.Absolute || options.gitRoot == null) return path;
  const local = posixRelative(options.gitRoot, path);
  if (posixIsAbsolute(local) || local === PARENT_SEGMENT || local.startsWith(`${PARENT_SEGMENT}/`)) return path;
  return local || ROOT_DISPLAY;
}

// src/ports/i18n.ts
var I18N_TEXT_DIRECTION = Object.freeze({
  Ltr: "ltr",
  Rtl: "rtl"
});

// src/ui/file-search-input.ts
var INPUT_HEIGHT = 1;
var MIN_INPUT_WIDTH = 1;
var EMPTY_INPUT = "";
var FILE_FILTER_PROMPT_LABEL = "/";
var LABEL_SUFFIX = ": ";
var CHARACTER_STEP = 1;
function renderFileSearchInput(options) {
  if (options.width <= 0) return createSurface(0, INPUT_HEIGHT);
  const window2 = inputWindow(options);
  const content = options.state.input.length === 0 ? clipToWidth2(options.placeholder, options.width - window2.prefixWidth) : window2.text;
  const surface = stringToSurface(fitLine(`${window2.prefix}${content}`, options.width), options.width, INPUT_HEIGHT);
  applyInputToken(surface, fileSearchInputToken(options.theme));
  if (options.focused && window2.cursorColumn < options.width) {
    const cell = surface.get(window2.cursorColumn, 0);
    surface.set(window2.cursorColumn, 0, { ...cell, ...inputCellStyle(options.theme.cursor.insert), empty: false });
  }
  return surface;
}
function inputWindow(options) {
  const label = options.label === FILE_FILTER_PROMPT_LABEL ? FILE_FILTER_PROMPT_LABEL : `${options.label}${LABEL_SUFFIX}`;
  const prefix = clipToWidth2(label, Math.max(0, options.width - MIN_INPUT_WIDTH));
  const prefixWidth = visibleLineLength(prefix);
  const capacity = Math.max(MIN_INPUT_WIDTH, options.width - prefixWidth);
  const characters = Array.from(options.state.input);
  const cursor = Math.max(0, Math.min(characters.length, options.state.cursorIndex));
  let startIndex = 0;
  while (startIndex < cursor && visibleLineLength(characters.slice(startIndex, cursor).join(EMPTY_INPUT)) >= capacity) {
    startIndex += CHARACTER_STEP;
  }
  return {
    prefix,
    prefixWidth,
    startIndex,
    text: clipToWidth2(characters.slice(startIndex).join(EMPTY_INPUT), capacity),
    cursorColumn: prefixWidth + visibleLineLength(characters.slice(startIndex, cursor).join(EMPTY_INPUT))
  };
}
function fileSearchCursorAtColumn(options, column) {
  const window2 = inputWindow(options);
  const characters = Array.from(options.state.input);
  let position = window2.prefixWidth;
  for (let index = window2.startIndex; index < characters.length; index += CHARACTER_STEP) {
    if (column <= position) return index;
    position += visibleLineLength(characters[index] ?? EMPTY_INPUT);
  }
  return characters.length;
}
function applyInputToken(surface, token) {
  for (let x = 0; x < surface.width; x += CHARACTER_STEP) {
    surface.set(x, 0, { ...surface.get(x, 0), ...inputCellStyle(token), empty: false });
  }
}
function inputCellStyle(token) {
  return { fg: token.fg, fgRGB: token.fgRGB, bg: token.bg, bgRGB: token.bgRGB, modifiers: token.modifiers == null ? void 0 : [...token.modifiers] };
}
function fileSearchInputToken(theme) {
  return theme.surface.currentLine.bg === theme.surface.drawer.bg ? theme.surface.workspace : theme.surface.currentLine;
}

// src/ui/footer-layout.ts
var FOOTER_GAP = "  ";
var GLOBAL_GAP_WIDTH = FOOTER_GAP.length;
var HALVES = 2;
function halfFooterWidth(width) {
  return Math.floor(width / HALVES);
}
function footerGlobalWidth(options) {
  return options.compact ? Math.min(visibleLineLength(options.summary) + GLOBAL_GAP_WIDTH, halfFooterWidth(options.width)) : 0;
}

// src/app/workspace/footer-global-observation.ts
var COPY = Object.freeze({
  ModifiedCount: "footer.status.modified_count",
  PendingCount: "footer.status.pending_count",
  BufferCount: "footer.status.buffer_count"
});
var SUMMARY_SEPARATOR = " \xB7 ";
function footerGlobalObservation(model) {
  const records = Object.values(model.buffers ?? {});
  const active = model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened ? model.textAuthority : void 0;
  const activeId = model.activeBufferId ?? active?.bufferId;
  const other = records.filter((record) => record.bufferId !== activeId && record.pathBinding !== model.editor?.path);
  const editors = other.map((record) => record.editorProjection);
  if (model.editor != null) editors.push(model.editor);
  const intents = other.map((record) => record.textAuthority.durability.intent);
  if (active != null) intents.push(active.durability.intent);
  const modified = editors.filter((editor) => editor.dirty).length;
  const pending = intents.filter((intent) => intent.kind === WorkspaceBufferIntentDurabilityKinds.Pending).length;
  const bufferCount = Math.max(records.length, editors.length);
  const modifiedText = model.i18n.t(COPY.ModifiedCount, { count: modified });
  const pendingText = pending > 0 ? model.i18n.t(COPY.PendingCount, { count: pending }) : "";
  return {
    workspace: model.workspaceRoot,
    globalEmphasis: [modified > 0 ? modifiedText : "", pendingText].filter(Boolean),
    globalSummary: [modifiedText, pendingText, model.i18n.t(COPY.BufferCount, { count: bufferCount })].filter(Boolean).join(SUMMARY_SEPARATOR),
    globalCompact: [modifiedText, pendingText].filter(Boolean).join(SUMMARY_SEPARATOR)
  };
}

// src/ui/workspace-file-filter-prompt.ts
var FILTER_PLACEHOLDER_KEY = "fileExplorer.placeholder";
function fileSearchInputOptions(model, width) {
  return {
    state: fileSearchState(model),
    label: FILE_FILTER_PROMPT_LABEL,
    placeholder: model.i18n.t(FILTER_PLACEHOLDER_KEY),
    focused: fileSearchHasFocus(model),
    width,
    theme: model.jeditTheme
  };
}
function fileFilterPromptWidth(model) {
  if (model.footerVisible && model.footerLayout !== FOOTER_LAYOUT.Compact) return model.columns;
  const global = footerGlobalObservation(model).globalCompact;
  return model.columns - footerGlobalWidth({ width: model.columns, summary: global, compact: true });
}
function fileFilterPromptX(model) {
  return model.i18n.direction === I18N_TEXT_DIRECTION.Rtl ? model.columns - fileFilterPromptWidth(model) : 0;
}

// src/app/settings-footer-rows.ts
var SECTION = "settings.sections.appearance";
var ON = "settings.values.on";
var OFF = "settings.values.off";
var COPY2 = Object.freeze({
  FooterLabel: "settings.rows.footer.label",
  FooterDescription: "settings.rows.footer.description",
  LayoutLabel: "settings.rows.footer_layout.label",
  LayoutDescription: "settings.rows.footer_layout.description",
  FilepathsLabel: "settings.rows.filepaths.label",
  FilepathsDescription: "settings.rows.filepaths.description",
  PathsAbsolute: "settings.values.paths_absolute",
  PathsGitRoot: "settings.values.paths_git_root"
});
var ROW_IDS = Object.freeze({ Footer: "footer", FooterLayout: "footer-layout", Filepaths: "filepaths" });
var LAYOUT_LABELS = {
  [FOOTER_LAYOUT.Focused]: "settings.values.footer_focused",
  [FOOTER_LAYOUT.PerPane]: "settings.values.footer_per_pane",
  [FOOTER_LAYOUT.Compact]: "settings.values.footer_compact"
};
function footerVisibilityRow(state, action, kind) {
  return {
    id: ROW_IDS.Footer,
    section: state.i18n.t(SECTION),
    label: state.i18n.t(COPY2.FooterLabel),
    description: state.i18n.t(COPY2.FooterDescription),
    valueLabel: state.i18n.t(state.footerVisible ? ON : OFF),
    kind,
    checked: state.footerVisible,
    action
  };
}
function footerLayoutRow(state, action, kind) {
  const valueLabel = state.i18n.t(LAYOUT_LABELS[state.footerLayout ?? FOOTER_LAYOUT.Focused]);
  return {
    id: ROW_IDS.FooterLayout,
    section: state.i18n.t(SECTION),
    label: state.i18n.t(COPY2.LayoutLabel),
    description: state.i18n.t(COPY2.LayoutDescription, { layout: valueLabel }),
    valueLabel,
    kind,
    action
  };
}
function filepathStyleRow(state, action, kind) {
  const valueLabel = state.i18n.t(state.filepathStyle === FILEPATH_STYLE.Absolute ? COPY2.PathsAbsolute : COPY2.PathsGitRoot);
  return {
    id: ROW_IDS.Filepaths,
    section: state.i18n.t(SECTION),
    label: state.i18n.t(COPY2.FilepathsLabel),
    description: state.i18n.t(COPY2.FilepathsDescription, { style: valueLabel }),
    valueLabel,
    kind,
    action
  };
}

// src/app/keybindings.ts
var JEDIT_KEY_ACTION = {
  OpenSettings: /* @__PURE__ */ Symbol("jedit.key.action.open-settings"),
  ToggleMarkdownPreview: /* @__PURE__ */ Symbol("jedit.key.action.toggle-markdown-preview"),
  ToggleTheme: /* @__PURE__ */ Symbol("jedit.key.action.toggle-theme")
};
var KEY_F2 = "f2";
var KEY_F3 = "f3";
var KEY_Q = "q";
var KEY_T = "t";
var MODIFIER_CTRL = "ctrl";
var MODIFIER_ALT = "alt";
var MODIFIER_SHIFT = "shift";
var KEY_SIGNATURE_SEPARATOR = "+";
var DUPLICATE_BINDING_PREFIX = "Duplicate jedit key binding";
var JEDIT_SETTINGS_TOGGLE_KEY = KEY_F2;
var JEDIT_SETTINGS_TOGGLE_LABEL = KEY_F2;
var JEDIT_SETTINGS_CLOSE_KEY = KEY_Q;
var JEDIT_SETTINGS_CLOSE_LABEL = KEY_Q;
var JEDIT_MARKDOWN_PREVIEW_TOGGLE_KEY = KEY_F3;
var JEDIT_MARKDOWN_PREVIEW_TOGGLE_LABEL = KEY_F3;
var JEDIT_THEME_TOGGLE_KEY = KEY_T;
var JEDIT_THEME_TOGGLE_LABEL = formatJeditKeyLabel({
  key: JEDIT_THEME_TOGGLE_KEY,
  ctrl: true
});
var JEDIT_KEY_BINDINGS = ensureUniqueJeditKeyBindings([
  {
    action: JEDIT_KEY_ACTION.OpenSettings,
    key: JEDIT_SETTINGS_TOGGLE_KEY,
    label: JEDIT_SETTINGS_TOGGLE_LABEL
  },
  {
    action: JEDIT_KEY_ACTION.ToggleMarkdownPreview,
    key: JEDIT_MARKDOWN_PREVIEW_TOGGLE_KEY,
    label: JEDIT_MARKDOWN_PREVIEW_TOGGLE_LABEL
  },
  {
    action: JEDIT_KEY_ACTION.ToggleTheme,
    key: JEDIT_THEME_TOGGLE_KEY,
    label: JEDIT_THEME_TOGGLE_LABEL,
    ctrl: true
  }
]);
function ensureUniqueJeditKeyBindings(bindings) {
  const seen = /* @__PURE__ */ new Map();
  for (const binding of bindings) {
    const signature = keyBindingSignature(binding);
    const previous = seen.get(signature);
    if (previous != null && previous.action !== binding.action) {
      throw new DuplicateKeyBindingError(`${DUPLICATE_BINDING_PREFIX}: ${signature} is used by "${previous.label}" and "${binding.label}"`);
    }
    seen.set(signature, binding);
  }
  return bindings;
}
function formatJeditKeyLabel(binding) {
  return keyBindingSignature(binding);
}
function keyBindingSignature(binding) {
  const parts = [];
  if (binding.ctrl === true) {
    parts.push(MODIFIER_CTRL);
  }
  if (binding.alt === true) {
    parts.push(MODIFIER_ALT);
  }
  if (binding.shift === true) {
    parts.push(MODIFIER_SHIFT);
  }
  parts.push(binding.key);
  return parts.join(KEY_SIGNATURE_SEPARATOR);
}

// src/app/leader-input-keys.ts
var LEADER_INPUT_KEYS = Object.freeze({
  Space: "space",
  LiteralSpace: " ",
  Escape: "escape"
});

// src/ports/jim-settings.ts
var JimSettingsIssueKinds = Object.freeze({
  Invalid: /* @__PURE__ */ Symbol("jim.settings.invalid"),
  Read: /* @__PURE__ */ Symbol("jim.settings.read"),
  Write: /* @__PURE__ */ Symbol("jim.settings.write"),
  Unavailable: /* @__PURE__ */ Symbol("jim.settings.unavailable")
});

// src/app/leader-settings-row.ts
var LEADER_SETTING_ROW_ID = "leader";
var LEADER_SETTINGS_COPY = Object.freeze({
  Section: "settings.sections.keybindings",
  Label: "settings.rows.leader.label",
  Description: "settings.rows.leader.description",
  Capture: "settings.rows.leader.capture",
  CaptureHint: "settings.rows.leader.capture_hint",
  CapturingValue: "settings.rows.leader.capturing_value",
  Space: "settings.rows.leader.space",
  Backslash: "settings.rows.leader.backslash",
  Invalid: "settings.rows.leader.invalid",
  Input: "settings.rows.leader.invalid_key",
  Read: "settings.rows.leader.read_error",
  Write: "settings.rows.leader.write_error",
  Unavailable: "settings.rows.leader.unavailable"
});
var ISSUE_COPY = /* @__PURE__ */ new Map([
  [JimSettingsIssueKinds.Invalid, LEADER_SETTINGS_COPY.Invalid],
  [JimSettingsIssueKinds.Read, LEADER_SETTINGS_COPY.Read],
  [JimSettingsIssueKinds.Write, LEADER_SETTINGS_COPY.Write],
  [JimSettingsIssueKinds.Unavailable, LEADER_SETTINGS_COPY.Unavailable]
]);
function leaderSettingsRow(state) {
  const key = state.leaderKey ?? LeaderKey.Default;
  return {
    id: LEADER_SETTING_ROW_ID,
    section: state.i18n.t(LEADER_SETTINGS_COPY.Section),
    label: state.i18n.t(LEADER_SETTINGS_COPY.Label),
    description: leaderDescription(state),
    valueLabel: state.leaderCaptureActive ? state.i18n.t(LEADER_SETTINGS_COPY.CapturingValue) : leaderValueLabel(key, state.i18n),
    kind: JEDIT_SETTING_ROW_KIND.Choice,
    action: JEDIT_SETTING_ACTION.CaptureLeader
  };
}
function leaderValueLabel(key, i18n) {
  if (key.value === LEADER_INPUT_KEYS.LiteralSpace) return i18n.t(LEADER_SETTINGS_COPY.Space);
  return key.value === LeaderKey.Default.value ? i18n.t(LEADER_SETTINGS_COPY.Backslash) : key.value;
}
function leaderDescription(state) {
  if (state.leaderCaptureActive) {
    return state.i18n.t(state.leaderCaptureInvalid ? LEADER_SETTINGS_COPY.Input : LEADER_SETTINGS_COPY.Capture);
  }
  const issue = state.leaderSettingsIssue;
  if (issue != null) {
    const message2 = state.i18n.t(ISSUE_COPY.get(issue.kind) ?? LEADER_SETTINGS_COPY.Invalid);
    return issue.detail == null ? message2 : `${message2} ${issue.detail}`;
  }
  return state.i18n.t(LEADER_SETTINGS_COPY.Description);
}

// src/app/settings-session.ts
var JEDIT_SETTING_ACTION = {
  CycleTheme: /* @__PURE__ */ Symbol("jedit.settings.action.cycle-theme"),
  ToggleThemeMode: /* @__PURE__ */ Symbol("jedit.settings.action.toggle-theme-mode"),
  ToggleFooter: /* @__PURE__ */ Symbol("jedit.settings.action.toggle-footer"),
  CycleFilepaths: /* @__PURE__ */ Symbol("jedit.settings.action.cycle-filepaths"),
  CycleFooterLayout: /* @__PURE__ */ Symbol("jedit.settings.action.cycle-footer-layout"),
  ToggleLineNumberMode: /* @__PURE__ */ Symbol("jedit.settings.action.toggle-line-number-mode"),
  ToggleGutterDimmed: /* @__PURE__ */ Symbol("jedit.settings.action.toggle-gutter-dimmed"),
  CycleCausalGutterBasis: /* @__PURE__ */ Symbol("jedit.settings.action.cycle-causal-gutter-basis"),
  ToggleMarkdownPreview: /* @__PURE__ */ Symbol("jedit.settings.action.toggle-markdown-preview"),
  OpenDiagnostics: /* @__PURE__ */ Symbol("jedit.settings.action.open-diagnostics"),
  CycleLocale: /* @__PURE__ */ Symbol("jedit.settings.action.cycle-locale"),
  SelectLocale: /* @__PURE__ */ Symbol("jedit.settings.action.select-locale"),
  CaptureLeader: /* @__PURE__ */ Symbol("jedit.settings.action.capture-leader")
};
var JEDIT_SETTING_ROW_KIND = {
  Choice: /* @__PURE__ */ Symbol("jedit.settings.row.choice"),
  Option: /* @__PURE__ */ Symbol("jedit.settings.row.option"),
  Toggle: /* @__PURE__ */ Symbol("jedit.settings.row.toggle")
};
var SETTINGS_ACTIVATE_NEXT_DELTA = 1;
var SETTINGS_ACTIVATE_PREVIOUS_DELTA = -1;
var SETTINGS_SECTION_LANGUAGE = "Language";
var ROW_ID_LANGUAGE = "language";
var ROW_ID_THEME = "theme";
var ROW_ID_THEME_MODE = "theme-mode";
var ROW_ID_LINE_NUMBERS = "line-numbers";
var ROW_ID_GUTTER_DIMMED = "gutter-dimmed";
var ROW_ID_CAUSAL_GUTTER_BASIS = "causal-gutter-basis";
var ROW_ID_MARKDOWN_PREVIEW = "markdown-preview";
var ROW_ID_DIAGNOSTICS = "diagnostics";
var SETTINGS_LANGUAGE_LABEL = "Language";
var KEY_ESCAPE = "escape";
var KEY_DOWN = "down";
var KEY_UP = "up";
var KEY_LEFT = "left";
var KEY_RIGHT = "right";
var KEY_J = "j";
var KEY_K = "k";
var KEY_ENTER = "enter";
var KEY_SPACE = " ";
var KEY_SPACE_CANONICAL = "space";
var FOCUS_STEP_FORWARD = 1;
var FOCUS_STEP_BACKWARD = -1;
var SETTINGS_I18N_KEYS = Object.freeze({
  SectionAppearance: "settings.sections.appearance",
  SectionEditor: "settings.sections.editor",
  SectionRuntime: "settings.sections.runtime",
  ThemeLabel: "settings.rows.theme.label",
  ThemeDescription: "settings.rows.theme.description",
  ThemeModeLabel: "settings.rows.theme_mode.label",
  ThemeModeDescription: "settings.rows.theme_mode.description",
  FooterLabel: "settings.rows.footer.label",
  FooterDescription: "settings.rows.footer.description",
  LineNumbersLabel: "settings.rows.line_numbers.label",
  LineNumbersDescription: "settings.rows.line_numbers.description",
  GutterDimmedLabel: "settings.rows.gutter_dimmed.label",
  GutterDimmedDescription: "settings.rows.gutter_dimmed.description",
  CausalGutterBasisLabel: "settings.rows.causal_gutter_basis.label",
  CausalGutterBasisDescription: "settings.rows.causal_gutter_basis.description",
  MarkdownPreviewLabel: "settings.rows.markdown_preview.label",
  MarkdownPreviewDescription: "settings.rows.markdown_preview.description",
  DiagnosticsLabel: "settings.rows.diagnostics.label",
  DiagnosticsDescription: "settings.rows.diagnostics.description",
  ValueOn: "settings.values.on",
  ValueOff: "settings.values.off",
  ValueThemeModeDark: "settings.values.theme_mode_dark",
  ValueThemeModeLight: "settings.values.theme_mode_light",
  ValueLineNumbersAbsolute: "settings.values.line_numbers_absolute",
  ValueLineNumbersRelative: "settings.values.line_numbers_relative",
  ValueCausalGutterLastSave: "settings.values.causal_gutter_last_save",
  ValueCausalGutterImport: "settings.values.causal_gutter_import",
  ValueCausalGutterSelectedCheckpoint: "settings.values.causal_gutter_selected_checkpoint",
  ValueCausalGutterSelectedTick: "settings.values.causal_gutter_selected_tick",
  ValueSource: "settings.values.source",
  ValuePreview: "settings.values.preview",
  ValueOpen: "settings.values.open"
});
var SETTINGS_KEY_ACTION = {
  Close: /* @__PURE__ */ Symbol("jedit.settings.key-action.close"),
  Down: /* @__PURE__ */ Symbol("jedit.settings.key-action.down"),
  Up: /* @__PURE__ */ Symbol("jedit.settings.key-action.up"),
  Activate: /* @__PURE__ */ Symbol("jedit.settings.key-action.activate"),
  ActivatePrevious: /* @__PURE__ */ Symbol("jedit.settings.key-action.activate-previous"),
  ActivateNext: /* @__PURE__ */ Symbol("jedit.settings.key-action.activate-next")
};
var SETTINGS_KEY_ACTIONS = /* @__PURE__ */ new Map([
  [KEY_ESCAPE, SETTINGS_KEY_ACTION.Close],
  [JEDIT_SETTINGS_CLOSE_KEY, SETTINGS_KEY_ACTION.Close],
  [KEY_DOWN, SETTINGS_KEY_ACTION.Down],
  [KEY_J, SETTINGS_KEY_ACTION.Down],
  [KEY_UP, SETTINGS_KEY_ACTION.Up],
  [KEY_K, SETTINGS_KEY_ACTION.Up],
  [KEY_LEFT, SETTINGS_KEY_ACTION.ActivatePrevious],
  [KEY_RIGHT, SETTINGS_KEY_ACTION.ActivateNext],
  [KEY_ENTER, SETTINGS_KEY_ACTION.Activate],
  [KEY_SPACE, SETTINGS_KEY_ACTION.Activate],
  [KEY_SPACE_CANONICAL, SETTINGS_KEY_ACTION.Activate]
]);
var SETTINGS_ACTION_HANDLERS = /* @__PURE__ */ new Map([
  [JEDIT_SETTING_ACTION.CycleFilepaths, "cycleFilepaths"],
  [JEDIT_SETTING_ACTION.CaptureLeader, "captureLeader"],
  [JEDIT_SETTING_ACTION.CycleTheme, "cycleTheme"],
  [JEDIT_SETTING_ACTION.ToggleThemeMode, "toggleThemeMode"],
  [JEDIT_SETTING_ACTION.ToggleFooter, "toggleFooter"],
  [JEDIT_SETTING_ACTION.ToggleLineNumberMode, "toggleLineNumberMode"],
  [JEDIT_SETTING_ACTION.ToggleGutterDimmed, "toggleGutterDimmed"],
  [JEDIT_SETTING_ACTION.ToggleMarkdownPreview, "toggleMarkdownPreview"],
  [JEDIT_SETTING_ACTION.OpenDiagnostics, "openDiagnostics"]
]);
function jeditSettingsRows(state) {
  const rows = [
    languageSettingsRow(state.i18n),
    themeSettingsRow(state),
    themeModeSettingsRow(state),
    footerVisibilityRow(state, JEDIT_SETTING_ACTION.ToggleFooter, JEDIT_SETTING_ROW_KIND.Toggle),
    footerLayoutRow(state, JEDIT_SETTING_ACTION.CycleFooterLayout, JEDIT_SETTING_ROW_KIND.Choice),
    filepathStyleRow(state, JEDIT_SETTING_ACTION.CycleFilepaths, JEDIT_SETTING_ROW_KIND.Choice),
    lineNumbersSettingsRow(state),
    gutterDimmedSettingsRow(state),
    causalGutterBasisSettingsRow(state)
  ];
  if (state.markdownPreviewActive) {
    rows.push(markdownPreviewSettingsRow(state));
  }
  if (state.diagnosticsAvailable) {
    rows.push(diagnosticsSettingsRow(state.i18n));
  }
  rows.push(leaderSettingsRow(state));
  return rows;
}
function languageSettingsRow(i18n) {
  const active = activeSettingsLocale(i18n);
  const index = settingsLocaleIndex(i18n);
  return {
    id: ROW_ID_LANGUAGE,
    section: SETTINGS_SECTION_LANGUAGE,
    label: SETTINGS_LANGUAGE_LABEL,
    description: `${active.locale} ${active.direction.toUpperCase()}`,
    valueLabel: `< ${active.label} > ${index + 1}/${settingsLocaleCount(i18n)}`,
    kind: JEDIT_SETTING_ROW_KIND.Choice,
    action: JEDIT_SETTING_ACTION.CycleLocale
  };
}
function activeSettingsLocale(i18n) {
  return i18n.locales.find((locale) => locale.locale === i18n.locale) ?? {
    locale: i18n.locale,
    label: i18n.localeLabel,
    direction: i18n.direction
  };
}
function settingsLocaleIndex(i18n) {
  const index = i18n.locales.findIndex((locale) => locale.locale === i18n.locale);
  return index < 0 ? 0 : index;
}
function settingsLocaleCount(i18n) {
  return Math.max(1, i18n.locales.length);
}
function themeSettingsRow(state) {
  return {
    id: ROW_ID_THEME,
    section: state.i18n.t(SETTINGS_I18N_KEYS.SectionAppearance),
    label: state.i18n.t(SETTINGS_I18N_KEYS.ThemeLabel),
    description: state.i18n.t(SETTINGS_I18N_KEYS.ThemeDescription),
    valueLabel: state.jeditTheme.name,
    kind: JEDIT_SETTING_ROW_KIND.Choice,
    action: JEDIT_SETTING_ACTION.CycleTheme
  };
}
function themeModeSettingsRow(state) {
  return {
    id: ROW_ID_THEME_MODE,
    section: state.i18n.t(SETTINGS_I18N_KEYS.SectionAppearance),
    label: state.i18n.t(SETTINGS_I18N_KEYS.ThemeModeLabel),
    description: state.i18n.t(SETTINGS_I18N_KEYS.ThemeModeDescription),
    valueLabel: settingsThemeModeLabel(state),
    kind: JEDIT_SETTING_ROW_KIND.Choice,
    action: JEDIT_SETTING_ACTION.ToggleThemeMode
  };
}
function lineNumbersSettingsRow(state) {
  return {
    id: ROW_ID_LINE_NUMBERS,
    section: state.i18n.t(SETTINGS_I18N_KEYS.SectionEditor),
    label: state.i18n.t(SETTINGS_I18N_KEYS.LineNumbersLabel),
    description: state.i18n.t(SETTINGS_I18N_KEYS.LineNumbersDescription),
    valueLabel: settingsLineNumberModeLabel(state),
    kind: JEDIT_SETTING_ROW_KIND.Choice,
    action: JEDIT_SETTING_ACTION.ToggleLineNumberMode
  };
}
function gutterDimmedSettingsRow(state) {
  const checked = state.gutterDimmed === true;
  return {
    id: ROW_ID_GUTTER_DIMMED,
    section: state.i18n.t(SETTINGS_I18N_KEYS.SectionEditor),
    label: state.i18n.t(SETTINGS_I18N_KEYS.GutterDimmedLabel),
    description: state.i18n.t(SETTINGS_I18N_KEYS.GutterDimmedDescription),
    valueLabel: state.i18n.t(checked ? SETTINGS_I18N_KEYS.ValueOn : SETTINGS_I18N_KEYS.ValueOff),
    kind: JEDIT_SETTING_ROW_KIND.Toggle,
    checked,
    action: JEDIT_SETTING_ACTION.ToggleGutterDimmed
  };
}
function causalGutterBasisSettingsRow(state) {
  return {
    id: ROW_ID_CAUSAL_GUTTER_BASIS,
    section: state.i18n.t(SETTINGS_I18N_KEYS.SectionEditor),
    label: state.i18n.t(SETTINGS_I18N_KEYS.CausalGutterBasisLabel),
    description: state.i18n.t(SETTINGS_I18N_KEYS.CausalGutterBasisDescription),
    valueLabel: settingsCausalGutterBasisLabel(state),
    kind: JEDIT_SETTING_ROW_KIND.Choice,
    action: JEDIT_SETTING_ACTION.CycleCausalGutterBasis
  };
}
function markdownPreviewSettingsRow(state) {
  return {
    id: ROW_ID_MARKDOWN_PREVIEW,
    section: state.i18n.t(SETTINGS_I18N_KEYS.SectionEditor),
    label: state.i18n.t(SETTINGS_I18N_KEYS.MarkdownPreviewLabel),
    description: state.i18n.t(SETTINGS_I18N_KEYS.MarkdownPreviewDescription),
    valueLabel: state.viewMode === ViewModes.Preview ? state.i18n.t(SETTINGS_I18N_KEYS.ValuePreview) : state.i18n.t(SETTINGS_I18N_KEYS.ValueSource),
    kind: JEDIT_SETTING_ROW_KIND.Choice,
    action: JEDIT_SETTING_ACTION.ToggleMarkdownPreview
  };
}
function diagnosticsSettingsRow(i18n) {
  return {
    id: ROW_ID_DIAGNOSTICS,
    section: i18n.t(SETTINGS_I18N_KEYS.SectionRuntime),
    label: i18n.t(SETTINGS_I18N_KEYS.DiagnosticsLabel),
    description: i18n.t(SETTINGS_I18N_KEYS.DiagnosticsDescription),
    valueLabel: i18n.t(SETTINGS_I18N_KEYS.ValueOpen),
    kind: JEDIT_SETTING_ROW_KIND.Choice,
    action: JEDIT_SETTING_ACTION.OpenDiagnostics
  };
}
function settingsThemeModeLabel(state) {
  return state.jeditTheme.mode === JEDIT_THEME_MODE.Light ? state.i18n.t(SETTINGS_I18N_KEYS.ValueThemeModeLight) : state.i18n.t(SETTINGS_I18N_KEYS.ValueThemeModeDark);
}
function settingsLineNumberModeLabel(state) {
  return state.lineNumberMode === SOURCE_LINE_NUMBER_MODE.Relative ? state.i18n.t(SETTINGS_I18N_KEYS.ValueLineNumbersRelative) : state.i18n.t(SETTINGS_I18N_KEYS.ValueLineNumbersAbsolute);
}
function settingsCausalGutterBasisLabel(state) {
  if (state.causalGutterBasis?.kind === WorkspaceCausalGutterBasisKinds.Import) {
    return state.i18n.t(SETTINGS_I18N_KEYS.ValueCausalGutterImport);
  }
  return state.i18n.t(SETTINGS_I18N_KEYS.ValueCausalGutterLastSave);
}
function moveSettingsFocusIndex(index, delta, rowCount) {
  if (rowCount <= 0) {
    return 0;
  }
  return positiveModulo2(clampSettingsFocusIndex(index, rowCount) + delta, rowCount);
}
function clampSettingsFocusIndex(index, rowCount) {
  if (rowCount <= 0) {
    return 0;
  }
  return Math.max(0, Math.min(index, rowCount - 1));
}
function positiveModulo2(value, size) {
  return (value % size + size) % size;
}
function updateJeditSettingsFromKey(msg, model, rows, handlers) {
  const action = settingsKeyAction(msg.key);
  return action == null ? [model, []] : reduceSettingsKeyAction(action, model, rows, handlers);
}
function settingsKeyAction(key) {
  return SETTINGS_KEY_ACTIONS.get(key);
}
function reduceSettingsKeyAction(action, model, rows, handlers) {
  if (action === SETTINGS_KEY_ACTION.Close) {
    return [{ ...model, settingsOpen: false }, []];
  }
  if (action === SETTINGS_KEY_ACTION.Down) {
    return [moveHostFocus(model, FOCUS_STEP_FORWARD, rows.length), []];
  }
  if (action === SETTINGS_KEY_ACTION.Up) {
    return [moveHostFocus(model, FOCUS_STEP_BACKWARD, rows.length), []];
  }
  return activateSettingsRow(
    model,
    rows[clampSettingsFocusIndex(model.settingsFocusIndex, rows.length)],
    handlers,
    settingsActivationDelta(action)
  );
}
function settingsActivationDelta(action) {
  return action === SETTINGS_KEY_ACTION.ActivatePrevious ? SETTINGS_ACTIVATE_PREVIOUS_DELTA : SETTINGS_ACTIVATE_NEXT_DELTA;
}
function moveHostFocus(model, delta, rowCount) {
  return {
    ...model,
    settingsFocusIndex: moveSettingsFocusIndex(model.settingsFocusIndex, delta, rowCount)
  };
}
function activateSettingsRow(model, row, handlers, delta) {
  const action = row?.action;
  if (action === JEDIT_SETTING_ACTION.CycleFooterLayout) {
    return handlers.cycleFooterLayout(model, delta);
  }
  if (action === JEDIT_SETTING_ACTION.CycleLocale) {
    return handlers.cycleLocale(model, delta);
  }
  if (action === JEDIT_SETTING_ACTION.CycleCausalGutterBasis) {
    return handlers.cycleCausalGutterBasis(model, delta);
  }
  if (action === JEDIT_SETTING_ACTION.SelectLocale && row?.locale != null) {
    return handlers.selectLocale(model, row.locale);
  }
  const handlerName = action == null ? void 0 : SETTINGS_ACTION_HANDLERS.get(action);
  return handlerName == null ? [model, []] : handlers[handlerName](model);
}

// src/ui/settings-drawer.ts
var SETTINGS_DRAWER_MIN_WIDTH = 28;
var SETTINGS_DRAWER_MAX_WIDTH = 42;
var SETTINGS_DRAWER_WIDTH_RATIO = 0.3;
var SETTINGS_HINT_ROW = 1;
var SETTINGS_FIRST_ROW = 3;
var SETTINGS_LEFT_PAD = 0;
var SETTINGS_ROW_GAP = 1;
var SETTINGS_ROW_HEIGHT = 2;
var SETTINGS_SELECTED_MARK = "\u203A";
var SETTINGS_UNSELECTED_MARK = " ";
var SETTINGS_CHOICE_MARK = "\u21BB";
var SETTINGS_OPTION_SELECTED_MARK = "[x]";
var SETTINGS_OPTION_MARK = "[ ]";
var SETTINGS_CHECKED_MARK = "\u2611";
var SETTINGS_UNCHECKED_MARK = "\u2610";
var SETTINGS_CLOSE_HINT = `${JEDIT_SETTINGS_TOGGLE_LABEL.toUpperCase()}/Esc/${JEDIT_SETTINGS_CLOSE_LABEL} close`;
var SETTINGS_TITLE = "Settings";
var SETTINGS_FALLBACK_FOREGROUND = "#e2e7ec";
var SETTINGS_FALLBACK_BACKGROUND = "#0e1116";
var SETTINGS_BODY_HORIZONTAL_BORDER = 4;
var SETTINGS_BODY_VERTICAL_BORDER = 2;
var SETTINGS_FALLBACK_CONTENT_X = 2;
var SETTINGS_FALLBACK_CONTENT_Y = 1;
function resolveSettingsDrawerWidth(columns) {
  const boundedColumns = Math.max(SETTINGS_DRAWER_MIN_WIDTH, columns);
  return Math.min(
    Math.max(SETTINGS_DRAWER_MIN_WIDTH, Math.floor(boundedColumns * SETTINGS_DRAWER_WIDTH_RATIO)),
    Math.max(SETTINGS_DRAWER_MIN_WIDTH, boundedColumns - SETTINGS_LEFT_PAD),
    SETTINGS_DRAWER_MAX_WIDTH
  );
}
function renderSettingsDrawer(options) {
  if (options.width <= 0 || options.height <= 0) {
    return createSurface(Math.max(0, options.width), Math.max(0, options.height));
  }
  const content = renderSettingsDrawerBody({
    ...options,
    width: Math.max(1, options.width - SETTINGS_BODY_HORIZONTAL_BORDER),
    height: Math.max(0, options.height - SETTINGS_BODY_VERTICAL_BORDER)
  });
  const overlay = drawer({
    anchor: "left",
    title: SETTINGS_TITLE,
    content,
    screenWidth: options.width,
    screenHeight: options.height,
    width: options.width,
    borderToken: tokenValue(settingsDrawerTextToken(options.theme, options.theme.chrome.activeEdge)),
    bgToken: tokenValue(options.theme.surface.drawer)
  });
  const surface = overlay.surface ?? renderSettingsDrawerFallback(options, content);
  paintSettingsChrome(surface, options.theme);
  return surface;
}
function renderSettingsDrawerFallback(options, content) {
  const surface = createSurface(options.width, options.height);
  fillSurface2(surface, options.theme.surface.drawer);
  surface.blit(content, SETTINGS_FALLBACK_CONTENT_X, SETTINGS_FALLBACK_CONTENT_Y);
  return surface;
}
function renderSettingsDrawerBody(options) {
  const surface = createSurface(options.width, options.height);
  fillSurface2(surface, options.theme.surface.drawer);
  paintText2(surface, options.closeHint ?? SETTINGS_CLOSE_HINT, SETTINGS_LEFT_PAD, SETTINGS_HINT_ROW, settingsHintToken(options));
  const firstVisibleRow2 = firstVisibleSettingsRow(options.rows, options.selectedIndex, options.height);
  for (const layout of settingsRowLayouts(options.rows, firstVisibleRow2)) {
    if (layout.section != null && layout.sectionY != null) {
      paintText2(
        surface,
        layout.section,
        SETTINGS_LEFT_PAD,
        layout.sectionY,
        settingsDrawerTextToken(
          options.theme,
          options.theme.markdown.get(JEDIT_MARKDOWN_TOKEN.HeadingSoft) ?? options.theme.surface.drawer
        )
      );
    }
    paintSettingsRow(surface, {
      row: layout.row,
      selected: layout.index === options.selectedIndex,
      x: SETTINGS_LEFT_PAD,
      y: layout.rowY,
      theme: options.theme
    });
    if (layout.rowY >= options.height) {
      break;
    }
  }
  return surface;
}
function paintSettingsRow(surface, options) {
  if (options.y >= surface.height) {
    return;
  }
  const label = fitLine(settingsRowLabel(options), Math.max(1, surface.width - options.x));
  const labelToken = options.selected ? filledSelectionToken(options.theme) : options.theme.surface.drawer;
  paintText2(surface, label, options.x, options.y, labelToken);
  if (options.y + 1 < surface.height) {
    const descriptionToken = settingsDrawerTextToken(
      options.theme,
      options.theme.source.get(JEDIT_SOURCE_TOKEN.Comment) ?? options.theme.surface.drawer
    );
    paintText2(surface, `  ${options.row.description}`, options.x, options.y + 1, descriptionToken);
  }
}
function settingsHintToken(options) {
  return settingsDrawerTextToken(
    options.theme,
    options.theme.source.get(JEDIT_SOURCE_TOKEN.Comment) ?? options.theme.surface.drawer
  );
}
function settingsDrawerTextToken(theme, foreground) {
  return {
    ...foreground,
    bg: theme.surface.drawer.bg,
    bgRGB: theme.surface.drawer.bgRGB
  };
}
function settingsRowLabel(options) {
  const mark = options.selected ? SETTINGS_SELECTED_MARK : SETTINGS_UNSELECTED_MARK;
  const value = options.row.valueLabel.length > 0 ? ` ${options.row.valueLabel}` : "";
  return `${mark} ${rowMark(options.row)} ${options.row.label}${value}`;
}
function rowMark(row) {
  if (row.kind === JEDIT_SETTING_ROW_KIND.Choice) {
    return SETTINGS_CHOICE_MARK;
  }
  if (row.kind === JEDIT_SETTING_ROW_KIND.Option) {
    return row.checked === true ? SETTINGS_OPTION_SELECTED_MARK : SETTINGS_OPTION_MARK;
  }
  return row.checked === true ? SETTINGS_CHECKED_MARK : SETTINGS_UNCHECKED_MARK;
}
function firstVisibleSettingsRow(rows, selectedIndex, height) {
  const selected = clampedSettingsRowIndex(rows, selectedIndex);
  let first = selected;
  while (first > 0 && selectedSettingsRowFits(rows, first - 1, selected, height)) {
    first -= 1;
  }
  return first;
}
function clampedSettingsRowIndex(rows, selectedIndex) {
  return Math.max(0, Math.min(selectedIndex, rows.length - 1));
}
function selectedSettingsRowFits(rows, firstIndex, selectedIndex, height) {
  return selectedSettingsRowBottom(rows, firstIndex, selectedIndex) <= height;
}
function selectedSettingsRowBottom(rows, firstIndex, selectedIndex) {
  const selectedLayout = settingsRowLayouts(rows, firstIndex, selectedIndex).find((layout) => layout.index === selectedIndex);
  return selectedLayout == null ? SETTINGS_FIRST_ROW : selectedLayout.rowY + SETTINGS_ROW_HEIGHT;
}
function settingsRowLayouts(rows, firstIndex, lastIndex = rows.length - 1) {
  const layouts = [];
  let y = SETTINGS_FIRST_ROW;
  let section = "";
  for (let index = firstIndex; index < rows.length && index <= lastIndex; index += 1) {
    const row = rows[index];
    if (row == null) {
      continue;
    }
    let sectionY;
    let sectionTitle;
    if (row.section !== section) {
      section = row.section;
      sectionTitle = section;
      sectionY = y;
      y += SETTINGS_ROW_GAP;
    }
    layouts.push(sectionTitle == null || sectionY == null ? { index, row, rowY: y } : { index, row, section: sectionTitle, sectionY, rowY: y });
    y += SETTINGS_ROW_HEIGHT;
  }
  return layouts;
}
function paintText2(surface, text, x, y, token) {
  if (y < 0 || y >= surface.height || x >= surface.width) {
    return;
  }
  const width = Math.max(1, surface.width - x);
  const line = stringToSurface(fitLine(text, width), width, 1);
  applyToken2(line, token);
  surface.blit(line, x, y);
}
function fillSurface2(surface, token) {
  surface.fill({
    char: " ",
    fg: token.fg,
    fgRGB: token.fgRGB,
    bg: token.bg,
    bgRGB: token.bgRGB,
    empty: false
  });
}
function applyToken2(surface, token) {
  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      const cell = surface.get(x, y);
      surface.set(x, y, {
        ...cell,
        fg: token.fg,
        fgRGB: token.fgRGB,
        bg: token.bg,
        bgRGB: token.bgRGB,
        modifiers: token.modifiers == null ? void 0 : [...token.modifiers],
        empty: false
      });
    }
  }
}
function tokenValue(token) {
  return {
    hex: colorHex(token.fg) ?? token.hex ?? SETTINGS_FALLBACK_FOREGROUND,
    bg: colorHex(token.bg) ?? SETTINGS_FALLBACK_BACKGROUND
  };
}
function paintSettingsChrome(surface, theme) {
  const border = settingsDrawerTextToken(theme, theme.chrome.activeEdge);
  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      const cell = surface.get(x, y);
      const painted = isSettingsBorder(x, y, surface) ? { ...cell, fg: border.fg, fgRGB: border.fgRGB, bg: border.bg, bgRGB: border.bgRGB, empty: false } : fillMissingSettingsStyle(cell, theme.surface.drawer);
      surface.set(x, y, painted);
    }
  }
}
function isSettingsBorder(x, y, surface) {
  return x === 0 || y === 0 || x === surface.width - 1 || y === surface.height - 1;
}
function fillMissingSettingsStyle(cell, token) {
  return {
    ...cell,
    fg: cell.fg ?? token.fg,
    fgRGB: cell.fgRGB ?? token.fgRGB,
    bg: cell.bg ?? token.bg,
    bgRGB: cell.bgRGB ?? token.bgRGB,
    empty: false
  };
}

// src/app/workspace/footer-copy.ts
var FOOTER_COPY = Object.freeze({
  Files: "footer.mode.files",
  Graft: "footer.mode.graft",
  Preview: "footer.mode.preview",
  Browse: "footer.mode.browse",
  Settings: "footer.mode.settings",
  Filter: "footer.status.filter",
  FilterHint: "footer.hints.slash_filter",
  Nav: "footer.status.nav",
  Loading: "footer.status.loading",
  ReadOnly: "footer.status.read_only",
  Modified: "footer.status.modified",
  StartupTitle: "startupFileModal.title",
  LeaderCapture: LEADER_SETTINGS_COPY.Capture
});

// src/app/workspace/footer-surface-observation.ts
var COPY3 = FOOTER_COPY;
var EDITOR_MODE_COPY = Object.freeze({
  [EditorModes.Insert]: "footer.mode.insert",
  [EditorModes.Normal]: "footer.mode.normal"
});
var RANK_SEPARATOR = "/";
var FLAG_SEPARATOR = " ";
var LABEL_SEPARATOR = " ";
function footerSurfaceObservation(model, pane) {
  const facts = pane === FocusPanes.Files ? filesFacts(model) : pane === FocusPanes.Graft ? graftFacts(model) : viewerFacts(model);
  return { ...facts, active: !model.settingsOpen && !model.startupFileModalOpen && model.focusPane === pane };
}
function filesFacts(model) {
  const entries = fileSearchEntries(model);
  const selected = entries.findIndex(({ index }) => index === model.selectedIndex);
  const mode = model.i18n.t(fileSearchHasFocus(model) ? COPY3.Filter : COPY3.Nav).toUpperCase();
  return {
    label: `${model.i18n.t(COPY3.Files).toUpperCase()}${LABEL_SEPARATOR}${mode}`,
    identity: entries[selected]?.entry.path ?? model.cwd,
    identityIsPath: true,
    detail: `${Math.max(0, selected + 1)}${RANK_SEPARATOR}${entries.length}`
  };
}
function graftFacts(model) {
  const item = model.graftInfo?.outlineItems[model.graftSelectedIndex];
  return {
    label: `${model.i18n.t(COPY3.Graft).toUpperCase()}${LABEL_SEPARATOR}${model.i18n.t(COPY3.Nav).toUpperCase()}`,
    identity: item?.name ?? model.graftInfo?.path ?? model.cwd,
    identityIsPath: item == null,
    detail: model.graftLoading ? model.i18n.t(COPY3.Loading) : `${item == null ? 0 : model.graftSelectedIndex + 1}${RANK_SEPARATOR}${model.graftInfo?.outlineItems.length ?? 0}`
  };
}
function viewerFacts(model) {
  if (model.fileExplorerPreview != null && model.focusPane === FocusPanes.Files) return {
    label: model.i18n.t(COPY3.Preview).toUpperCase(),
    identity: model.fileExplorerPreview.entry.path,
    identityIsPath: true,
    detail: model.i18n.t(COPY3.ReadOnly),
    detailEmphasized: true
  };
  const editor = model.editor;
  if (editor == null) return { label: model.i18n.t(COPY3.Browse).toUpperCase(), identity: model.cwd, identityIsPath: true, detail: "" };
  const mode = model.i18n.t(model.viewMode === ViewModes.Preview ? COPY3.Preview : EDITOR_MODE_COPY[editor.mode]);
  const flags = [editor.dirty ? model.i18n.t(COPY3.Modified) : "", editor.readOnly ? model.i18n.t(COPY3.ReadOnly) : ""].filter(Boolean);
  return {
    label: mode.toUpperCase(),
    emphasis: [editor.pendingNormal ?? "", ...flags].filter(Boolean).join(FLAG_SEPARATOR),
    identity: editor.path,
    identityIsPath: true,
    detail: `${editor.cursorRow + 1}:${editor.cursorCol + 1}`
  };
}

// src/app/workspace/settings-footer-layout.ts
var SAVE_FAILED_COPY = Object.freeze({ Title: "settings.toast.save_failed_title", Message: "settings.toast.save_failed_message" });
function cycleWorkspaceFooterLayout(model, delta, context) {
  const layout = nextFooterLayout(model.footerLayout, delta);
  if (context.footerPreferences?.saveLayout(layout).ok !== false) return reconcileFooterViewport(model, { ...model, footerLayout: layout }, context);
  return footerPreferenceFailure(model, context);
}
function footerPreferenceFailure(model, context) {
  if (context.createNotificationTickCmd == null) return [model, []];
  return pushNotificationToast(model, {
    title: model.i18n.t(SAVE_FAILED_COPY.Title),
    message: model.i18n.t(SAVE_FAILED_COPY.Message),
    variant: NotificationVariants.Toast,
    tone: NotificationTones.Error,
    placement: NotificationPlacements.LowerRight
  }, context.nowMs?.() ?? model.time, context.createNotificationTickCmd);
}
function cycleWorkspaceFilepaths(model, context) {
  const filepathStyle = nextFilepathStyle(model.filepathStyle);
  if (context.footerPreferences?.saveFilepaths(filepathStyle).ok === false) return footerPreferenceFailure(model, context);
  return [{ ...model, filepathStyle }, []];
}
function reconcileFooterViewport(before, model, context) {
  const viewport2 = editorViewport(model);
  if (model.editor == null || viewport2.height === editorViewport(before).height) return [model, []];
  const next = { ...model, editor: ensureEditorVisible(model.editor, viewport2.width, viewport2.height) };
  return context.sourceHighlighter == null ? [next, []] : beginWorkspaceSourceHighlightRefresh(next, viewport2, context.sourceHighlighter);
}

// src/app/workspace/graft-diagnostics.ts
var DIAGNOSTICS_ERROR_FALLBACK = "diagnostics failed without an error message";
function beginGraftDiagnosticsRefresh(model, diagnostics) {
  const requestId = model.graftDiagnosticsRequestId + 1;
  return [
    {
      ...model,
      settingsDiagnosticsOpen: true,
      graftDiagnosticsLoading: true,
      graftDiagnosticsRequestId: requestId
    },
    [createGraftDiagnosticsCmd(requestId, diagnostics)]
  ];
}
function applyGraftDiagnostics(model, requestId, report) {
  return requestId === model.graftDiagnosticsRequestId ? {
    ...model,
    graftDiagnostics: report,
    graftDiagnosticsLoading: false
  } : model;
}
function createGraftDiagnosticsCmd(requestId, diagnostics) {
  return async () => ({
    type: WorkspaceMessageTypes.GraftDiagnostics,
    requestId,
    report: await loadGraftDiagnosticsReport(diagnostics)
  });
}
async function loadGraftDiagnosticsReport(diagnostics) {
  try {
    return await diagnostics.loadDiagnostics();
  } catch (cause) {
    return diagnostics.failedDiagnostics({
      message: cause instanceof Error ? cause.message : cause == null ? DIAGNOSTICS_ERROR_FALLBACK : String(cause)
    });
  }
}

// src/ports/source-highlighter.ts
var COMMENT_ROLE_DESCRIPTION = "jedit.source-highlight.comment";
var FUNCTION_ROLE_DESCRIPTION = "jedit.source-highlight.function";
var KEYWORD_ROLE_DESCRIPTION = "jedit.source-highlight.keyword";
var NUMBER_ROLE_DESCRIPTION = "jedit.source-highlight.number";
var OPERATOR_ROLE_DESCRIPTION = "jedit.source-highlight.operator";
var PROPERTY_ROLE_DESCRIPTION = "jedit.source-highlight.property";
var PUNCTUATION_ROLE_DESCRIPTION = "jedit.source-highlight.punctuation";
var STRING_ROLE_DESCRIPTION = "jedit.source-highlight.string";
var TYPE_ROLE_DESCRIPTION = "jedit.source-highlight.type";
var VARIABLE_ROLE_DESCRIPTION = "jedit.source-highlight.variable";
var SOURCE_HIGHLIGHT_ROLE = {
  Comment: Symbol(COMMENT_ROLE_DESCRIPTION),
  Function: Symbol(FUNCTION_ROLE_DESCRIPTION),
  Keyword: Symbol(KEYWORD_ROLE_DESCRIPTION),
  Number: Symbol(NUMBER_ROLE_DESCRIPTION),
  Operator: Symbol(OPERATOR_ROLE_DESCRIPTION),
  Property: Symbol(PROPERTY_ROLE_DESCRIPTION),
  Punctuation: Symbol(PUNCTUATION_ROLE_DESCRIPTION),
  String: Symbol(STRING_ROLE_DESCRIPTION),
  Type: Symbol(TYPE_ROLE_DESCRIPTION),
  Variable: Symbol(VARIABLE_ROLE_DESCRIPTION)
};

// src/ui/theme-builder.ts
var COLOR_CHANNEL_MIN = 0;
var COLOR_CHANNEL_MAX2 = 255;
var HEX_RADIX2 = 16;
var HEX_PAIR_WIDTH2 = 2;
var PERCENT_START = 0;
var PERCENT_END = 1;
var MODE_LUMINANCE_THRESHOLD = 128;
var LUMINANCE_RED_WEIGHT2 = 0.2126;
var LUMINANCE_GREEN_WEIGHT2 = 0.7152;
var LUMINANCE_BLUE_WEIGHT2 = 0.0722;
var RgbColor = class {
  red;
  green;
  blue;
  hex;
  rgb;
  constructor(red, green, blue) {
    this.red = clampChannel(red);
    this.green = clampChannel(green);
    this.blue = clampChannel(blue);
    this.rgb = [this.red, this.green, this.blue];
    this.hex = rgbHex(this.red, this.green, this.blue);
  }
  to(next) {
    return new ThemeColorTransitionDraft(this, next);
  }
  toTokenValue() {
    return styleTokenFromDraft({ foregroundColor: this });
  }
};
var ThemeColorVariable = class {
  red;
  green;
  blue;
  hex;
  rgb;
  variableName;
  constructor(variableName, color2) {
    this.variableName = variableName;
    this.red = color2.red;
    this.green = color2.green;
    this.blue = color2.blue;
    this.rgb = color2.rgb;
    this.hex = color2.hex;
  }
  to(next) {
    return new ThemeColorTransitionDraft(this, next);
  }
  toTokenValue() {
    return styleTokenFromDraft({ foregroundColor: this });
  }
};
var ThemeColorTransition = class {
  kind = JEDIT_COLOR_EFFECT.Transition;
  from;
  to;
  easing;
  durationSeconds;
  constructor(from, to, easing, durationSeconds) {
    this.from = from;
    this.to = to;
    this.easing = easing;
    this.durationSeconds = durationSeconds;
  }
};
var ThemeColorTransitionDraft = class {
  from;
  toColor;
  constructor(from, toColor) {
    this.from = from;
    this.toColor = toColor;
  }
  linear(durationSeconds) {
    return this.transition(JEDIT_EASING.Linear, durationSeconds);
  }
  easeIn(durationSeconds) {
    return this.transition(JEDIT_EASING.EaseIn, durationSeconds);
  }
  easeOut(durationSeconds) {
    return this.transition(JEDIT_EASING.EaseOut, durationSeconds);
  }
  easeInOut(durationSeconds) {
    return this.transition(JEDIT_EASING.EaseInOut, durationSeconds);
  }
  transition(easing, durationSeconds) {
    return new ThemeColorTransition(this.from, this.toColor, easing, Math.max(0, durationSeconds));
  }
};
function rgb(red, green, blue) {
  return new RgbColor(red, green, blue);
}
function defineJeditTheme(name, build, options = {}) {
  const variables = /* @__PURE__ */ new Map();
  const draft = createThemeDraft(variables);
  build(draft);
  const surface = buildSurfaceTokens(draft);
  return {
    name,
    mode: options.mode ?? inferThemeMode(surface.workspace),
    familyName: options.familyName ?? name,
    variantSource: options.variantSource ?? JEDIT_THEME_VARIANT_SOURCE.Authored,
    companionThemeName: options.companionThemeName,
    variables,
    source: buildSourceTokens(draft.source),
    sourceRoleMap: sourceRoleMap(),
    markdown: buildMarkdownTokens(draft.markdown),
    surface,
    cursor: {
      normal: styleTokenFromDraft(draft.cursor.normal),
      insert: styleTokenFromDraft(draft.cursor.insert)
    },
    chrome: {
      activeEdge: styleTokenFromDraft(draft.chrome.activeEdge),
      titleLogo: styleTokenFromDraft(draft.chrome.titleLogo),
      titleLogoShadow: styleTokenFromDraft(draft.chrome.titleLogoShadow),
      titleSceneNear: styleTokenFromDraft(draft.chrome.titleSceneNear),
      titleSceneFar: styleTokenFromDraft(draft.chrome.titleSceneFar)
    },
    gutter: buildGutterVariants(draft)
  };
}
function buildGutterVariants(draft) {
  return {
    normal: buildGutterTokens(draft.gutter.normal),
    dimmed: buildGutterTokens(draft.gutter.dimmed)
  };
}
function buildSurfaceTokens(draft) {
  return {
    workspace: styleTokenFromDraft(draft.surface.workspace),
    currentLine: styleTokenFromDraft(draft.surface.currentLine),
    drawer: styleTokenFromDraft(draft.surface.drawer),
    header: styleTokenFromDraft(draft.surface.header),
    footer: styleTokenFromDraft(draft.surface.footer)
  };
}
function sourceRoleMap() {
  return /* @__PURE__ */ new Map([
    [SOURCE_HIGHLIGHT_ROLE.Comment, JEDIT_SOURCE_TOKEN.Comment],
    [SOURCE_HIGHLIGHT_ROLE.Function, JEDIT_SOURCE_TOKEN.Function],
    [SOURCE_HIGHLIGHT_ROLE.Keyword, JEDIT_SOURCE_TOKEN.Keyword],
    [SOURCE_HIGHLIGHT_ROLE.Number, JEDIT_SOURCE_TOKEN.Number],
    [SOURCE_HIGHLIGHT_ROLE.Operator, JEDIT_SOURCE_TOKEN.Operator],
    [SOURCE_HIGHLIGHT_ROLE.Property, JEDIT_SOURCE_TOKEN.Property],
    [SOURCE_HIGHLIGHT_ROLE.Punctuation, JEDIT_SOURCE_TOKEN.Punctuation],
    [SOURCE_HIGHLIGHT_ROLE.String, JEDIT_SOURCE_TOKEN.String],
    [SOURCE_HIGHLIGHT_ROLE.Type, JEDIT_SOURCE_TOKEN.Type],
    [SOURCE_HIGHLIGHT_ROLE.Variable, JEDIT_SOURCE_TOKEN.Variable]
  ]);
}
function createThemeDraft(variables) {
  return {
    style: JEDIT_TEXT_MODIFIER,
    source: createSourceDrafts(),
    markdown: createMarkdownDrafts(),
    surface: { workspace: {}, currentLine: {}, drawer: {}, header: {}, footer: {} },
    cursor: { normal: {}, insert: {} },
    chrome: createChromeDrafts(),
    gutter: createGutterVariantDrafts(),
    rgb,
    variable(name, color2) {
      if (variables.has(name)) {
        throw new DuplicateThemeVariableError(`Duplicate theme variable name: ${name}`);
      }
      const variable = new ThemeColorVariable(name, color2);
      variables.set(name, variable);
      return variable;
    },
    gradient(first, second) {
      return {
        stops: [
          gradientStop(first, PERCENT_START),
          gradientStop(second, PERCENT_END)
        ]
      };
    },
    spring(input) {
      return input;
    }
  };
}
function createChromeDrafts() {
  return {
    activeEdge: {},
    titleLogo: {},
    titleLogoShadow: {},
    titleSceneNear: {},
    titleSceneFar: {}
  };
}
function createGutterVariantDrafts() {
  return { normal: createGutterDrafts(), dimmed: createGutterDrafts() };
}
function createGutterDrafts() {
  return {
    background: {},
    lineNumber: {},
    currentLineNumber: {},
    rule: {},
    inserted: {},
    modified: {},
    deleted: {},
    pending: {},
    obstructed: {}
  };
}
function buildGutterTokens(draft) {
  return {
    background: styleTokenFromDraft(draft.background),
    lineNumber: styleTokenFromDraft(draft.lineNumber),
    currentLineNumber: styleTokenFromDraft(draft.currentLineNumber),
    rule: styleTokenFromDraft(draft.rule),
    inserted: styleTokenFromDraft(draft.inserted),
    modified: styleTokenFromDraft(draft.modified),
    deleted: styleTokenFromDraft(draft.deleted),
    pending: styleTokenFromDraft(draft.pending),
    obstructed: styleTokenFromDraft(draft.obstructed)
  };
}
function createSourceDrafts() {
  return {
    comment: {},
    function: {},
    keyword: {},
    number: {},
    operator: {},
    property: {},
    punctuation: {},
    string: {},
    type: {},
    variable: {}
  };
}
function createMarkdownDrafts() {
  return {
    body: {},
    headingStrong: {},
    heading: {},
    headingSoft: {},
    listMarker: {},
    quoteMarker: {},
    quoteText: {},
    code: {},
    inlineCode: {},
    rule: {}
  };
}
function buildSourceTokens(draft) {
  return /* @__PURE__ */ new Map([
    [JEDIT_SOURCE_TOKEN.Comment, styleTokenFromDraft(draft.comment)],
    [JEDIT_SOURCE_TOKEN.Function, styleTokenFromDraft(draft.function)],
    [JEDIT_SOURCE_TOKEN.Keyword, styleTokenFromDraft(draft.keyword)],
    [JEDIT_SOURCE_TOKEN.Number, styleTokenFromDraft(draft.number)],
    [JEDIT_SOURCE_TOKEN.Operator, styleTokenFromDraft(draft.operator)],
    [JEDIT_SOURCE_TOKEN.Property, styleTokenFromDraft(draft.property)],
    [JEDIT_SOURCE_TOKEN.Punctuation, styleTokenFromDraft(draft.punctuation)],
    [JEDIT_SOURCE_TOKEN.String, styleTokenFromDraft(draft.string)],
    [JEDIT_SOURCE_TOKEN.Type, styleTokenFromDraft(draft.type)],
    [JEDIT_SOURCE_TOKEN.Variable, styleTokenFromDraft(draft.variable)]
  ]);
}
function buildMarkdownTokens(draft) {
  return /* @__PURE__ */ new Map([
    [JEDIT_MARKDOWN_TOKEN.Body, styleTokenFromDraft(draft.body)],
    [JEDIT_MARKDOWN_TOKEN.HeadingStrong, styleTokenFromDraft(draft.headingStrong)],
    [JEDIT_MARKDOWN_TOKEN.Heading, styleTokenFromDraft(draft.heading)],
    [JEDIT_MARKDOWN_TOKEN.HeadingSoft, styleTokenFromDraft(draft.headingSoft)],
    [JEDIT_MARKDOWN_TOKEN.ListMarker, styleTokenFromDraft(draft.listMarker)],
    [JEDIT_MARKDOWN_TOKEN.QuoteMarker, styleTokenFromDraft(draft.quoteMarker)],
    [JEDIT_MARKDOWN_TOKEN.QuoteText, styleTokenFromDraft(draft.quoteText)],
    [JEDIT_MARKDOWN_TOKEN.Code, styleTokenFromDraft(draft.code)],
    [JEDIT_MARKDOWN_TOKEN.InlineCode, styleTokenFromDraft(draft.inlineCode)],
    [JEDIT_MARKDOWN_TOKEN.Rule, styleTokenFromDraft(draft.rule)]
  ]);
}
function styleTokenFromDraft(draft) {
  const foreground = draft.foregroundColor == null ? void 0 : colorEffectFromPaint(draft.foregroundColor);
  const background = draft.backgroundColor == null ? void 0 : colorEffectFromPaint(draft.backgroundColor);
  return {
    char: draft.char,
    hex: foreground?.from.hex,
    fg: foreground?.from.hex,
    fgRGB: foreground?.from.rgb,
    bg: background?.from.hex,
    bgRGB: background?.from.rgb,
    modifiers: draft.modifiers,
    foregroundEffect: foreground,
    backgroundEffect: background,
    foregroundVariables: foreground == null ? [] : variablesForEffect(foreground),
    backgroundVariables: background == null ? [] : variablesForEffect(background),
    gradient: draft.gradient,
    spring: draft.spring
  };
}
function colorEffectFromPaint(paint) {
  if (paint instanceof ThemeColorTransition) {
    return paint;
  }
  return {
    kind: JEDIT_COLOR_EFFECT.Solid,
    from: paint
  };
}
function variablesForEffect(effect) {
  const names = [effect.from.variableName];
  if ("to" in effect) {
    names.push(effect.to.variableName);
  }
  return names.filter((name) => name != null);
}
function gradientStop(color2, position) {
  return { color: color2, position };
}
function inferThemeMode(token) {
  const color2 = token.bgRGB ?? token.fgRGB;
  if (color2 == null) {
    return JEDIT_THEME_MODE.Dark;
  }
  return colorLuminance(color2) >= MODE_LUMINANCE_THRESHOLD ? JEDIT_THEME_MODE.Light : JEDIT_THEME_MODE.Dark;
}
function colorLuminance(color2) {
  return color2[0] * LUMINANCE_RED_WEIGHT2 + color2[1] * LUMINANCE_GREEN_WEIGHT2 + color2[2] * LUMINANCE_BLUE_WEIGHT2;
}
function clampChannel(value) {
  return Math.max(COLOR_CHANNEL_MIN, Math.min(COLOR_CHANNEL_MAX2, Math.round(value)));
}
function rgbHex(red, green, blue) {
  return `#${hexPair2(red)}${hexPair2(green)}${hexPair2(blue)}`;
}
function hexPair2(value) {
  return value.toString(HEX_RADIX2).padStart(HEX_PAIR_WIDTH2, "0");
}

// src/ui/jedit-theme-palettes.ts
var GRAPHITE_THEME_NAME = "graphite";
var MORNING_THEME_NAME = "morning";
var MONOKAI_THEME_NAME = "monokai";
var SOLARIZED_DARK_THEME_NAME = "solarized-dark";
var SOLARIZED_LIGHT_THEME_NAME = "solarized-light";
var DRACULA_THEME_NAME = "dracula";
var NORD_THEME_NAME = "nord";
var CATPPUCCIN_THEME_NAME = "catppuccin";
var SOLARIZED_FAMILY_NAME = "solarized";
var GRAPHITE_PALETTE = {
  ink: [226, 231, 236],
  muted: [126, 137, 148],
  accent: [216, 151, 255],
  info: [101, 194, 255],
  warning: [245, 184, 92],
  success: [124, 213, 156],
  surface: [14, 17, 22],
  surfaceRaised: [28, 32, 40],
  surfaceMuted: [22, 26, 33]
};
var MORNING_PALETTE = {
  ink: [34, 39, 46],
  muted: [112, 118, 126],
  accent: [170, 79, 31],
  info: [37, 118, 145],
  warning: [146, 95, 23],
  success: [53, 124, 84],
  surface: [244, 241, 232],
  surfaceRaised: [232, 228, 217],
  surfaceMuted: [222, 218, 208]
};
var MONOKAI_PALETTE = {
  ink: [248, 248, 242],
  muted: [117, 113, 94],
  accent: [249, 38, 114],
  info: [102, 217, 239],
  warning: [253, 151, 31],
  success: [166, 226, 46],
  surface: [39, 40, 34],
  surfaceRaised: [49, 50, 43],
  surfaceMuted: [58, 59, 50]
};
var MONOKAI_TITLE_SCENE_LIGHTING = {
  spotlight: [102, 217, 239],
  floorDark: [39, 40, 34],
  floorLight: [117, 113, 94]
};
var SOLARIZED_DARK_PALETTE = {
  ink: [238, 232, 213],
  muted: [131, 148, 150],
  accent: [211, 54, 130],
  info: [38, 139, 210],
  warning: [181, 137, 0],
  success: [133, 153, 0],
  surface: [0, 43, 54],
  surfaceRaised: [7, 54, 66],
  surfaceMuted: [1, 36, 45]
};
var SOLARIZED_LIGHT_PALETTE = {
  // Solarized base01 rather than base00. Upstream Solarized specifies base00
  // for light-mode body text, which measures 4.13:1 on base3 -- below WCAG AA
  // and reported as unreadable in use. base01 is a canonical Solarized colour
  // (its "emphasized content" ink) and reaches 4.99:1 without leaving the
  // palette.
  ink: [88, 110, 117],
  muted: [147, 161, 161],
  accent: [211, 54, 130],
  info: [38, 139, 210],
  warning: [181, 137, 0],
  success: [133, 153, 0],
  surface: [253, 246, 227],
  // Solarized base2 (238, 232, 213) leaves the current-line band at 4.39:1
  // against base01 ink. Lifted 20% toward base3, which is the smallest change
  // that reaches AA while still reading as a distinct tinted highlight.
  surfaceRaised: [241, 235, 216],
  surfaceMuted: [241, 235, 216]
};
var DRACULA_PALETTE = {
  ink: [248, 248, 242],
  muted: [98, 114, 164],
  accent: [189, 147, 249],
  info: [139, 233, 253],
  warning: [255, 184, 108],
  success: [80, 250, 123],
  surface: [40, 42, 54],
  surfaceRaised: [68, 71, 90],
  surfaceMuted: [50, 52, 67]
};
var NORD_PALETTE = {
  ink: [216, 222, 233],
  muted: [136, 151, 168],
  accent: [180, 142, 173],
  info: [136, 192, 208],
  warning: [235, 203, 139],
  success: [163, 190, 140],
  surface: [46, 52, 64],
  surfaceRaised: [59, 66, 82],
  surfaceMuted: [67, 76, 94]
};
var CATPPUCCIN_PALETTE = {
  ink: [205, 214, 244],
  muted: [147, 153, 178],
  accent: [203, 166, 247],
  info: [137, 180, 250],
  warning: [249, 226, 175],
  success: [166, 227, 161],
  surface: [30, 30, 46],
  surfaceRaised: [49, 50, 68],
  surfaceMuted: [69, 71, 90]
};
var DEFAULT_PALETTE_THEME_DEFINITION = {
  name: GRAPHITE_THEME_NAME,
  palette: GRAPHITE_PALETTE,
  options: { mode: JEDIT_THEME_MODE.Dark }
};
var BUILT_IN_PALETTE_THEME_DEFINITIONS = [
  DEFAULT_PALETTE_THEME_DEFINITION,
  {
    name: MORNING_THEME_NAME,
    palette: MORNING_PALETTE,
    options: { mode: JEDIT_THEME_MODE.Light }
  },
  {
    name: MONOKAI_THEME_NAME,
    palette: MONOKAI_PALETTE,
    options: {
      mode: JEDIT_THEME_MODE.Dark,
      titleSceneLighting: MONOKAI_TITLE_SCENE_LIGHTING
    }
  },
  {
    name: SOLARIZED_DARK_THEME_NAME,
    palette: SOLARIZED_DARK_PALETTE,
    options: {
      mode: JEDIT_THEME_MODE.Dark,
      familyName: SOLARIZED_FAMILY_NAME,
      companionThemeName: SOLARIZED_LIGHT_THEME_NAME
    }
  },
  {
    name: SOLARIZED_LIGHT_THEME_NAME,
    palette: SOLARIZED_LIGHT_PALETTE,
    options: {
      mode: JEDIT_THEME_MODE.Light,
      familyName: SOLARIZED_FAMILY_NAME,
      companionThemeName: SOLARIZED_DARK_THEME_NAME
    }
  },
  {
    name: DRACULA_THEME_NAME,
    palette: DRACULA_PALETTE,
    options: { mode: JEDIT_THEME_MODE.Dark }
  },
  {
    name: NORD_THEME_NAME,
    palette: NORD_PALETTE,
    options: { mode: JEDIT_THEME_MODE.Dark }
  },
  {
    name: CATPPUCCIN_THEME_NAME,
    palette: CATPPUCCIN_PALETTE,
    options: { mode: JEDIT_THEME_MODE.Dark }
  }
];

// src/ui/title-scene-lighting-tokens.ts
var TITLE_SCENE_SPOTLIGHT_VARIABLE = "title.scene.spotlight";
var TITLE_SCENE_FLOOR_DARK_VARIABLE = "title.scene.floor.dark";
var TITLE_SCENE_FLOOR_LIGHT_VARIABLE = "title.scene.floor.light";
var TITLE_SCENE_LIGHTING_VARIABLE = Object.freeze({
  Spotlight: TITLE_SCENE_SPOTLIGHT_VARIABLE,
  FloorDark: TITLE_SCENE_FLOOR_DARK_VARIABLE,
  FloorLight: TITLE_SCENE_FLOOR_LIGHT_VARIABLE
});

// src/ui/jedit-themes.ts
var VARIABLE_INK = "ink";
var VARIABLE_MUTED = "muted";
var VARIABLE_ACCENT = "accent";
var VARIABLE_INFO = "info";
var VARIABLE_WARNING = "warning";
var VARIABLE_SUCCESS = "success";
var VARIABLE_SURFACE = "surface";
var VARIABLE_SURFACE_RAISED = "surface.raised";
var VARIABLE_SURFACE_MUTED = "surface.muted";
var ACTIVE_EDGE_CHAR = "\u2591";
var COLOR_CHANNEL_MAX3 = 255;
var MIN_GUTTER_CONTRAST_RATIO = 3;
var GUTTER_VARIANT = Object.freeze({
  Normal: "normal",
  Dimmed: "dimmed"
});
var BUILT_IN_THEMES = BUILT_IN_PALETTE_THEME_DEFINITIONS.map(themeFromDefinition);
var DEFAULT_THEME = themeByName(DEFAULT_PALETTE_THEME_DEFINITION.name) ?? themeFromDefinition(DEFAULT_PALETTE_THEME_DEFINITION);
var GENERATED_COMPANION_CACHE = /* @__PURE__ */ new Map();
function resolveInitialJeditTheme(themeName) {
  const match = BUILT_IN_THEMES.find((theme) => theme.name === themeName);
  return match ?? DEFAULT_THEME;
}
function nextJeditTheme(current) {
  const currentName = current.variantSource === JEDIT_THEME_VARIANT_SOURCE.Generated ? current.companionThemeName : current.name;
  const currentIndex = BUILT_IN_THEMES.findIndex(
    (theme) => theme.name === currentName
  );
  const nextIndex = currentIndex < 0 ? 0 : (currentIndex + 1) % BUILT_IN_THEMES.length;
  return BUILT_IN_THEMES[nextIndex] ?? DEFAULT_THEME;
}
function oppositeJeditTheme(theme) {
  const authoredCompanion = theme.companionThemeName == null ? void 0 : themeByName(theme.companionThemeName);
  if (authoredCompanion != null) {
    return authoredCompanion;
  }
  const targetMode = oppositeThemeMode(theme.mode);
  const cacheKey = `${theme.name}:${targetMode}`;
  const cached = GENERATED_COMPANION_CACHE.get(cacheKey);
  if (cached != null) {
    return cached;
  }
  const generated = definePaletteTheme(
    `${theme.familyName}-${targetMode}`,
    oppositePalette(paletteFromTheme(theme)),
    {
      mode: targetMode,
      familyName: theme.familyName,
      variantSource: JEDIT_THEME_VARIANT_SOURCE.Generated,
      companionThemeName: theme.name
    }
  );
  GENERATED_COMPANION_CACHE.set(cacheKey, generated);
  return generated;
}
function definePaletteTheme(name, palette, options) {
  return defineJeditTheme(
    name,
    (draft) => {
      applyTitleSceneLightingVariables(draft, options.titleSceneLighting);
      applyThemeTokens(draft, paletteVariables(draft, palette));
    },
    {
      mode: options.mode,
      familyName: options.familyName,
      variantSource: options.variantSource,
      companionThemeName: options.companionThemeName
    }
  );
}
function themeFromDefinition(definition) {
  return definePaletteTheme(
    definition.name,
    definition.palette,
    definition.options
  );
}
function applyTitleSceneLightingVariables(draft, lighting) {
  if (lighting == null) {
    return;
  }
  defineOptionalThemeVariable(
    draft,
    TITLE_SCENE_LIGHTING_VARIABLE.Spotlight,
    lighting.spotlight
  );
  defineOptionalThemeVariable(
    draft,
    TITLE_SCENE_LIGHTING_VARIABLE.FloorDark,
    lighting.floorDark
  );
  defineOptionalThemeVariable(
    draft,
    TITLE_SCENE_LIGHTING_VARIABLE.FloorLight,
    lighting.floorLight
  );
}
function defineOptionalThemeVariable(draft, name, color2) {
  if (color2 != null) {
    variableFromRgb(draft, name, color2);
  }
}
function paletteVariables(draft, palette) {
  return {
    ink: variableFromRgb(draft, VARIABLE_INK, palette.ink),
    muted: variableFromRgb(draft, VARIABLE_MUTED, palette.muted),
    accent: variableFromRgb(draft, VARIABLE_ACCENT, palette.accent),
    info: variableFromRgb(draft, VARIABLE_INFO, palette.info),
    warning: variableFromRgb(draft, VARIABLE_WARNING, palette.warning),
    success: variableFromRgb(draft, VARIABLE_SUCCESS, palette.success),
    surface: variableFromRgb(draft, VARIABLE_SURFACE, palette.surface),
    surfaceRaised: variableFromRgb(
      draft,
      VARIABLE_SURFACE_RAISED,
      palette.surfaceRaised
    ),
    surfaceMuted: variableFromRgb(
      draft,
      VARIABLE_SURFACE_MUTED,
      palette.surfaceMuted
    )
  };
}
function variableFromRgb(draft, name, color2) {
  return draft.variable(name, draft.rgb(color2[0], color2[1], color2[2]));
}
function themeByName(themeName) {
  return BUILT_IN_THEMES.find((theme) => theme.name === themeName);
}
function oppositeThemeMode(mode) {
  return mode === JEDIT_THEME_MODE.Dark ? JEDIT_THEME_MODE.Light : JEDIT_THEME_MODE.Dark;
}
function oppositePalette(palette) {
  return contrastAdjustedPalette({
    ink: invertColor(palette.ink),
    muted: invertColor(palette.muted),
    accent: invertColor(palette.accent),
    info: invertColor(palette.info),
    warning: invertColor(palette.warning),
    success: invertColor(palette.success),
    surface: invertColor(palette.surface),
    surfaceRaised: invertColor(palette.surfaceRaised),
    surfaceMuted: invertColor(palette.surfaceMuted)
  });
}
function paletteFromTheme(theme) {
  return {
    ink: variableRgb(theme, VARIABLE_INK, [226, 231, 236]),
    muted: variableRgb(theme, VARIABLE_MUTED, [126, 137, 148]),
    accent: variableRgb(theme, VARIABLE_ACCENT, [216, 151, 255]),
    info: variableRgb(theme, VARIABLE_INFO, [101, 194, 255]),
    warning: variableRgb(theme, VARIABLE_WARNING, [245, 184, 92]),
    success: variableRgb(theme, VARIABLE_SUCCESS, [124, 213, 156]),
    surface: variableRgb(theme, VARIABLE_SURFACE, [14, 17, 22]),
    surfaceRaised: variableRgb(theme, VARIABLE_SURFACE_RAISED, [28, 32, 40]),
    surfaceMuted: variableRgb(theme, VARIABLE_SURFACE_MUTED, [22, 26, 33])
  };
}
function variableRgb(theme, name, fallback) {
  return theme.variables.get(name)?.rgb ?? fallback;
}
function invertColor(color2) {
  return [
    COLOR_CHANNEL_MAX3 - color2[0],
    COLOR_CHANNEL_MAX3 - color2[1],
    COLOR_CHANNEL_MAX3 - color2[2]
  ];
}
function applyThemeTokens(draft, variables) {
  applySurfaceThemeTokens(draft, variables);
  applyCursorThemeTokens(draft, variables);
  applyChromeThemeTokens(draft, variables);
  applyGutterThemeTokens(draft, variables);
  applySourceThemeTokens(draft, variables);
  applyMarkdownThemeTokens(draft, variables);
}
function applyGutterThemeTokens(draft, variables) {
  applyGutterVariant(draft.gutter.normal, variables, GUTTER_VARIANT.Normal);
  applyGutterVariant(draft.gutter.dimmed, variables, GUTTER_VARIANT.Dimmed);
}
function applyGutterVariant(tokens, variables, variant) {
  tokens.background.foregroundColor = readableGutterColor(variables.muted, variables);
  tokens.lineNumber.foregroundColor = readableGutterColor(variables.muted, variables);
  tokens.currentLineNumber.foregroundColor = readableGutterColor(variables.accent, variables);
  tokens.rule.foregroundColor = readableGutterColor(variables.muted, variables);
  tokens.inserted.foregroundColor = readableGutterColor(variables.success, variables);
  tokens.modified.foregroundColor = readableGutterColor(variables.info, variables);
  tokens.deleted.foregroundColor = readableGutterColor(variables.warning, variables);
  tokens.pending.foregroundColor = readableGutterColor(variables.info, variables);
  tokens.obstructed.foregroundColor = readableGutterColor(variables.warning, variables);
  for (const token of Object.values(tokens)) {
    token.backgroundColor = variables.surface;
    if (variant === GUTTER_VARIANT.Dimmed) {
      token.modifiers = [JEDIT_TEXT_MODIFIER.Dim];
    }
  }
  tokens.currentLineNumber.modifiers = variant === GUTTER_VARIANT.Dimmed ? [JEDIT_TEXT_MODIFIER.Bold, JEDIT_TEXT_MODIFIER.Dim] : [JEDIT_TEXT_MODIFIER.Bold];
}
function readableGutterColor(preferred, variables) {
  return contrastRatio(preferred.rgb, variables.surface.rgb) >= MIN_GUTTER_CONTRAST_RATIO ? preferred : variables.ink;
}
function applySurfaceThemeTokens(draft, variables) {
  draft.surface.workspace.foregroundColor = variables.ink;
  draft.surface.workspace.backgroundColor = variables.surface;
  draft.surface.currentLine.foregroundColor = variables.ink;
  draft.surface.currentLine.backgroundColor = variables.surfaceRaised;
  draft.surface.drawer.foregroundColor = variables.ink;
  draft.surface.drawer.backgroundColor = variables.surfaceMuted;
  draft.surface.header.foregroundColor = variables.ink;
  draft.surface.header.backgroundColor = variables.surfaceMuted;
  draft.surface.header.modifiers = [JEDIT_TEXT_MODIFIER.Bold];
  draft.surface.footer.foregroundColor = variables.ink;
  draft.surface.footer.backgroundColor = variables.surfaceMuted;
}
function applyCursorThemeTokens(draft, variables) {
  draft.cursor.normal.foregroundColor = variables.ink;
  draft.cursor.normal.backgroundColor = variables.accent;
  draft.cursor.normal.modifiers = [JEDIT_TEXT_MODIFIER.Inverse];
  draft.cursor.normal.spring = draft.spring({
    mass: 1,
    stiffness: 180,
    damping: 24
  });
  draft.cursor.insert.foregroundColor = variables.info;
  draft.cursor.insert.modifiers = [JEDIT_TEXT_MODIFIER.Underline];
}
function applyChromeThemeTokens(draft, variables) {
  draft.chrome.activeEdge.char = ACTIVE_EDGE_CHAR;
  draft.chrome.activeEdge.foregroundColor = variables.accent;
  draft.chrome.titleLogo.foregroundColor = variables.accent.to(variables.info).easeInOut(6);
  draft.chrome.titleLogo.backgroundColor = variables.surface;
  draft.chrome.titleLogo.modifiers = [JEDIT_TEXT_MODIFIER.Bold];
  draft.chrome.titleLogo.gradient = draft.gradient(
    variables.accent,
    variables.info
  );
  draft.chrome.titleLogoShadow.foregroundColor = variables.muted;
  draft.chrome.titleLogoShadow.backgroundColor = variables.surface;
  draft.chrome.titleLogoShadow.modifiers = [JEDIT_TEXT_MODIFIER.Dim];
  draft.chrome.titleSceneNear.foregroundColor = variables.ink;
  draft.chrome.titleSceneNear.backgroundColor = variables.surface;
  draft.chrome.titleSceneFar.foregroundColor = variables.muted;
  draft.chrome.titleSceneFar.backgroundColor = variables.surface;
}
function applySourceThemeTokens(draft, variables) {
  draft.source.comment.foregroundColor = variables.muted;
  draft.source.comment.modifiers = [
    JEDIT_TEXT_MODIFIER.Dim,
    JEDIT_TEXT_MODIFIER.Italic
  ];
  draft.source.function.foregroundColor = variables.accent;
  draft.source.keyword.foregroundColor = variables.accent.to(variables.info).easeIn(0.2);
  draft.source.keyword.modifiers = [JEDIT_TEXT_MODIFIER.Bold];
  draft.source.keyword.gradient = draft.gradient(
    variables.accent,
    variables.info
  );
  draft.source.keyword.spring = draft.spring({
    mass: 1,
    stiffness: 160,
    damping: 20
  });
  draft.source.number.foregroundColor = variables.info;
  draft.source.operator.foregroundColor = variables.warning;
  draft.source.property.foregroundColor = variables.ink;
  draft.source.punctuation.foregroundColor = variables.warning;
  draft.source.string.foregroundColor = variables.success;
  draft.source.type.foregroundColor = variables.accent;
  draft.source.variable.foregroundColor = variables.ink;
}
function applyMarkdownThemeTokens(draft, variables) {
  draft.markdown.body.foregroundColor = variables.ink;
  draft.markdown.headingStrong.foregroundColor = variables.accent;
  draft.markdown.headingStrong.modifiers = [JEDIT_TEXT_MODIFIER.Bold];
  draft.markdown.headingStrong.gradient = draft.gradient(
    variables.accent,
    variables.info
  );
  draft.markdown.heading.foregroundColor = variables.info;
  draft.markdown.heading.modifiers = [JEDIT_TEXT_MODIFIER.Bold];
  draft.markdown.headingSoft.foregroundColor = variables.warning;
  draft.markdown.headingSoft.modifiers = [JEDIT_TEXT_MODIFIER.Bold];
  draft.markdown.listMarker.foregroundColor = variables.accent;
  draft.markdown.quoteMarker.foregroundColor = variables.muted;
  draft.markdown.quoteText.foregroundColor = variables.info;
  draft.markdown.code.foregroundColor = variables.ink;
  draft.markdown.code.backgroundColor = variables.surfaceRaised;
  draft.markdown.inlineCode.foregroundColor = variables.warning;
  draft.markdown.inlineCode.backgroundColor = variables.surfaceRaised;
  draft.markdown.rule.foregroundColor = variables.muted;
}

// src/app/workspace/workspace-causal-line-change-refresh.ts
function beginWorkspaceCausalLineChangeRefresh(model, productionTextSession) {
  if (model.textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened) {
    return [model, []];
  }
  const durability = model.textAuthority.durability;
  const nextHeadId = workspaceCurrentCausalHeadId(durability);
  const changeBasisHeadId = workspaceCausalGutterBasisHeadId(
    model.causalGutterBasis,
    durability
  );
  const clearedAuthority = {
    ...model.textAuthority,
    durability: {
      ...durability,
      lineChanges: pendingWorkspaceCausalLineChanges(nextHeadId, changeBasisHeadId)
    }
  };
  const cleared = { ...model, textAuthority: clearedAuthority };
  if (nextHeadId == null || changeBasisHeadId == null || nextHeadId === changeBasisHeadId) {
    return [cleared, []];
  }
  return [cleared, [createWorkspaceCausalLineChangeRefreshCmd({
    bufferId: model.textAuthority.bufferId,
    productionTextSession,
    changeBasisHeadId,
    nextHeadId,
    atMs: model.time
  })]];
}
function ensureWorkspaceCausalLineChangeRefresh(model, productionTextSession) {
  if (model.textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened) {
    return [model, []];
  }
  const durability = model.textAuthority.durability;
  const nextHeadId = workspaceCurrentCausalHeadId(durability);
  const basisHeadId = workspaceCausalGutterBasisHeadId(model.causalGutterBasis, durability);
  const lineChanges = durability.lineChanges;
  return lineChanges.basisHeadId === basisHeadId && lineChanges.nextHeadId === nextHeadId ? [model, []] : beginWorkspaceCausalLineChangeRefresh(model, productionTextSession);
}
function createWorkspaceCausalLineChangeRefreshCmd(request) {
  return async () => ({
    type: WorkspaceMessageTypes.CausalLineChangesResult,
    bufferId: request.bufferId,
    basisHeadId: request.changeBasisHeadId,
    nextHeadId: request.nextHeadId,
    lineChanges: await observeWorkspaceCausalLineChanges(request, request.nextHeadId)
  });
}
function applyWorkspaceCausalLineChangeResult(msg, model) {
  if (model.textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened || model.textAuthority.bufferId !== msg.bufferId) {
    return [model, []];
  }
  const durability = model.textAuthority.durability;
  const currentHeadId = workspaceCurrentCausalHeadId(durability);
  const selectedBasisHeadId = workspaceCausalGutterBasisHeadId(
    model.causalGutterBasis,
    durability
  );
  if (currentHeadId !== msg.nextHeadId || selectedBasisHeadId !== msg.basisHeadId) {
    return [model, []];
  }
  return [{
    ...model,
    textAuthority: {
      ...model.textAuthority,
      durability: workspaceBufferDurabilityWithCausalLineChanges(
        durability,
        msg.basisHeadId,
        msg.nextHeadId,
        msg.lineChanges
      )
    }
  }, []];
}
function pendingWorkspaceCausalLineChanges(nextHeadId, basisHeadId) {
  if (nextHeadId != null && nextHeadId === basisHeadId) {
    return identityWorkspaceBufferCausalLineChanges(nextHeadId);
  }
  if (nextHeadId == null || basisHeadId == null) {
    return initialWorkspaceBufferCausalLineChanges(nextHeadId, basisHeadId);
  }
  return unavailableWorkspaceBufferCausalLineChanges(
    WorkspaceBufferCausalLineChangeUnavailableReasons.ObservationPending,
    { basisHeadId, nextHeadId }
  );
}

// src/app/workspace/settings.ts
var WorkspaceLocales = Object.freeze({
  Default: "en",
  Alternate: "me"
});
var WorkspaceTextDirections = Object.freeze({
  Ltr: "ltr",
  Rtl: "rtl"
});
function settingsRows(model) {
  return jeditSettingsRows({
    leaderKey: model.leaderKey,
    leaderCaptureActive: model.leaderCaptureActive,
    leaderCaptureInvalid: model.leaderCaptureInvalid,
    leaderSettingsIssue: model.leaderSettingsIssue,
    i18n: model.i18n,
    jeditTheme: model.jeditTheme,
    footerVisible: model.footerVisible,
    footerLayout: model.footerLayout,
    filepathStyle: model.filepathStyle,
    lineNumberMode: model.lineNumberMode,
    gutterDimmed: model.gutterDimmed,
    causalGutterBasis: model.causalGutterBasis,
    markdownPreviewActive: model.editor != null && isWorkspaceMarkdownFile(model.editor.path),
    diagnosticsAvailable: true,
    viewMode: model.viewMode
  });
}
function workspaceSettingsHandlers(context = {}) {
  return {
    captureLeader: (model) => [{
      ...model,
      leaderCaptureActive: true,
      leaderCaptureInvalid: false
    }, []],
    cycleTheme: (model) => [{
      ...model,
      jeditTheme: nextJeditTheme(model.jeditTheme)
    }, []],
    toggleThemeMode: (model) => [{
      ...model,
      jeditTheme: oppositeJeditTheme(model.jeditTheme)
    }, []],
    cycleFilepaths: (model) => cycleWorkspaceFilepaths(model, context),
    cycleFooterLayout: (model, delta) => cycleWorkspaceFooterLayout(model, delta, context),
    toggleFooter: (model) => [{
      ...model,
      footerVisible: !model.footerVisible
    }, []],
    toggleLineNumberMode: (model) => toggleWorkspaceLineNumberMode(model),
    toggleGutterDimmed: (model) => [{
      ...model,
      gutterDimmed: !model.gutterDimmed
    }, []],
    cycleCausalGutterBasis: (model, delta) => cycleWorkspaceCausalGutterBasis(model, delta, context),
    toggleMarkdownPreview: (model) => toggleWorkspaceMarkdownPreview(model),
    openDiagnostics: (model) => openWorkspaceDiagnostics(model, context),
    cycleLocale: (model, delta) => cycleWorkspaceLocale(model, delta),
    selectLocale: (model, locale) => [applyWorkspaceLocale(model, locale), []]
  };
}
function cycleWorkspaceCausalGutterBasis(model, delta, context) {
  const next = {
    ...model,
    causalGutterBasis: nextWorkspaceCausalGutterBasis(
      model.causalGutterBasis,
      delta
    )
  };
  return context.productionTextSession == null ? [next, []] : beginWorkspaceCausalLineChangeRefresh(next, context.productionTextSession);
}
function toggleWorkspaceLineNumberMode(model) {
  const next = {
    ...model,
    lineNumberMode: nextSourceLineNumberMode(model.lineNumberMode)
  };
  if (next.editor == null) {
    return [next, []];
  }
  const viewport2 = editorViewport(next);
  return [{
    ...next,
    editor: ensureEditorVisible(next.editor, viewport2.width, viewport2.height)
  }, []];
}
function applyWorkspaceLocale(model, locale) {
  return {
    ...model,
    i18n: model.i18n.withLocale(locale.locale)
  };
}
function cycleWorkspaceLocale(model, delta) {
  const locales2 = model.i18n.locales;
  if (locales2.length === 0) {
    return [model, []];
  }
  const index = locales2.findIndex((locale) => locale.locale === model.i18n.locale);
  const currentIndex = index < 0 ? 0 : index;
  const nextIndex = positiveModulo3(currentIndex + delta, locales2.length);
  const nextLocale = locales2[nextIndex] ?? locales2[currentIndex];
  return nextLocale == null ? [model, []] : [applyWorkspaceLocale(model, nextLocale), []];
}
function positiveModulo3(value, size) {
  return (value % size + size) % size;
}
function toggleWorkspaceMarkdownPreview(model) {
  if (model.editor == null || !isWorkspaceMarkdownFile(model.editor.path)) {
    return [model, []];
  }
  const nextMode = model.viewMode === ViewModes.Source ? ViewModes.Preview : ViewModes.Source;
  return [{ ...model, viewMode: nextMode }, []];
}
function openWorkspaceDiagnostics(model, context) {
  return context.graftDiagnostics == null ? [model, []] : beginGraftDiagnosticsRefresh(model, context.graftDiagnostics);
}

// src/ui/footer-cell-style.ts
function applyFooterRange(surface, range, token) {
  for (let x = range.x; x < Math.min(surface.width, range.x + range.width); x += 1) {
    const cell = surface.get(x, range.row);
    surface.set(x, range.row, {
      ...cell,
      fg: token.fg,
      fgRGB: token.fgRGB,
      bg: token.bg,
      bgRGB: token.bgRGB,
      modifiers: token.modifiers == null ? void 0 : [...token.modifiers],
      empty: false
    });
  }
}
function emphasizeFooterPhrases(surface, range, phrases, token) {
  const text = Array.from({ length: range.width }, (_, x) => surface.get(x + range.x, range.row).char).join("");
  for (const phrase of phrases) {
    const index = text.indexOf(phrase);
    if (index >= 0) applyFooterRange(surface, { ...range, x: range.x + visibleLineLength(text.slice(0, index)), width: visibleLineLength(phrase) }, token);
  }
}

// src/ui/workspace-footer-surface-utils.ts
var SURFACE_FILL_CHAR = " ";
function fillSurface3(surface, token) {
  surface.fill({
    char: SURFACE_FILL_CHAR,
    bg: token.bg,
    bgRGB: token.bgRGB,
    empty: false
  });
}
function applyBackground(surface, token) {
  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      const cell = surface.get(x, y);
      surface.set(x, y, {
        ...cell,
        char: cell.char.length > 0 ? cell.char : SURFACE_FILL_CHAR,
        bg: token.bg,
        bgRGB: token.bgRGB,
        empty: false
      });
    }
  }
}

// src/ui/workspace-command-line-footer.ts
var COMMAND_LINE_INVALID_KIND = "invalid";
var COMMAND_LINE_INVALID_MESSAGE_KEY = "footer.command.invalid";
var COMMAND_LINE_HINT_TAB_ACCEPT_KEY = "footer.command.hints.tab_accept";
var COMMAND_LINE_HINT_ENTER_RUN_KEY = "footer.command.hints.enter_run";
var COMMAND_LINE_HINT_ESC_CANCEL_KEY = "footer.command.hints.esc_cancel";
var COMMAND_LINE_PREFIX2 = ":";
var COMMAND_LINE_INVALID_SEPARATOR = "  ";
var FOOTER_HINT_SEPARATOR = " \xB7 ";
var FOOTER_LINE_HEIGHT = 1;
var FOOTER_ORIGIN = 0;
var FOOTER_PRIMARY_ROW = 0;
var FOOTER_ROWS = 2;
var FOOTER_SECONDARY_ROW = 1;
var MIN_FOOTER_CONTENT_WIDTH = 1;
function renderWorkspaceCommandLineFooter(state, width, background) {
  const surface = createSurface(width, FOOTER_ROWS);
  fillSurface3(surface, background);
  if (width <= FOOTER_ORIGIN) {
    return surface;
  }
  const primary = commandLinePrimaryLine(state, width, background);
  const secondary = footerLineSurface(
    state.contextLine,
    [],
    width,
    background,
    state.i18n.direction
  );
  surface.blit(primary.surface, primary.x, FOOTER_PRIMARY_ROW);
  surface.blit(secondary.surface, secondary.x, FOOTER_SECONDARY_ROW);
  return surface;
}
function workspaceCommandLineFooterHintLine(i18n) {
  return `[${[
    i18n.t(COMMAND_LINE_HINT_TAB_ACCEPT_KEY),
    i18n.t(COMMAND_LINE_HINT_ENTER_RUN_KEY),
    i18n.t(COMMAND_LINE_HINT_ESC_CANCEL_KEY)
  ].join(FOOTER_HINT_SEPARATOR)}]`;
}
function commandLinePrimaryLine(state, width, background) {
  return commandLineInvalid(state) ? invalidCommandLineSurface(state, width, background) : footerLineSurface(
    `${COMMAND_LINE_PREFIX2}${state.commandLine.input}`,
    [],
    width,
    background,
    state.i18n.direction
  );
}
function invalidCommandLineSurface(state, width, background) {
  const message2 = state.i18n.t(COMMAND_LINE_INVALID_MESSAGE_KEY);
  const text = [
    COMMAND_LINE_PREFIX2,
    state.commandLine.input,
    COMMAND_LINE_INVALID_SEPARATOR,
    message2
  ].join("");
  return footerLineSurface(
    text,
    invalidCommandLineStyleRanges(state, message2, background),
    width,
    background,
    state.i18n.direction
  );
}
function invalidCommandLineStyleRanges(state, message2, background) {
  const inputStart = COMMAND_LINE_PREFIX2.length;
  const inputEnd = inputStart + state.commandLine.input.length;
  const messageStart = inputEnd + COMMAND_LINE_INVALID_SEPARATOR.length;
  return [
    {
      start: inputStart,
      end: inputEnd,
      token: state.commandLineError ?? background
    },
    {
      start: messageStart,
      end: messageStart + message2.length,
      token: invalidMessageToken(background)
    }
  ];
}
function invalidMessageToken(background) {
  return {
    ...background,
    modifiers: [JEDIT_TEXT_MODIFIER.Dim]
  };
}
function commandLineInvalid(state) {
  return state.commandLine.dispatchPosture?.kind === COMMAND_LINE_INVALID_KIND;
}
function footerLineSurface(text, ranges, width, background, direction) {
  const content = footerLineContent(text, width);
  const contentWidth = Math.max(
    MIN_FOOTER_CONTENT_WIDTH,
    Math.min(width, visibleLineLength(content))
  );
  const lineSurface2 = stringToSurface(
    fitLine(content, contentWidth),
    contentWidth,
    FOOTER_LINE_HEIGHT
  );
  applyBackground(lineSurface2, background);
  applyStyleRanges(lineSurface2, ranges);
  return {
    surface: lineSurface2,
    x: direction === I18N_TEXT_DIRECTION.Rtl ? width - lineSurface2.width : FOOTER_ORIGIN
  };
}
function applyStyleRanges(surface, ranges) {
  for (const range of ranges) {
    applyStyleRange(surface, range);
  }
}
function applyStyleRange(surface, range) {
  for (let x = range.start; x < Math.min(range.end, surface.width); x += 1) {
    if (x >= FOOTER_ORIGIN) {
      const cell = surface.get(x, FOOTER_ORIGIN);
      surface.set(x, FOOTER_ORIGIN, {
        ...cell,
        fg: range.token.fg ?? cell.fg,
        fgRGB: range.token.fgRGB ?? cell.fgRGB,
        bg: range.token.bg ?? cell.bg,
        bgRGB: range.token.bgRGB ?? cell.bgRGB,
        modifiers: range.token.modifiers == null ? cell.modifiers : [...range.token.modifiers]
      });
    }
  }
}
function footerLineContent(text, width) {
  const clipped = clipToWidth2(text, width).trimEnd();
  return clipped.length > 0 ? clipped : " ";
}

// src/ui/footer-layout-view.ts
var PANE_DIVIDER = "\u2502";
var ONE_ROW2 = 1;
var LOCAL_ROW = 0;
var GLOBAL_ROW = 1;
var GAP = FOOTER_GAP;
function renderFooterLayout(options) {
  options = { ...options, background: options.presentation.mutedToken };
  const { presentation, width, background } = options;
  const surface = createSurface(width, presentation.hidden ? ONE_ROW2 : footerLayoutRows(presentation.layout));
  surface.fill({ char: " ", fg: background.fg, fgRGB: background.fgRGB, bg: background.bg, bgRGB: background.bgRGB });
  if (width <= 0) return surface;
  const compact = presentation.hidden || presentation.layout === FOOTER_LAYOUT.Compact;
  if (presentation.filterInput != null) paintFilter(surface, options);
  else if (options.command != null) paintCommand(surface, options);
  else if (presentation.layout === FOOTER_LAYOUT.PerPane) paintPaneStatuses(surface, options);
  else paintLocal(surface, options);
  if (!compact) {
    const globalLine = joinFooterSides(presentation.workspace, presentation.globalSummary, width, presentation.direction);
    paintLine(surface, globalLine, { row: GLOBAL_ROW, x: 0, width }, background);
  }
  paintGlobalEmphasis(surface, options);
  return surface;
}
function paintLocal(surface, options) {
  const { presentation, width, background } = options;
  const compact = presentation.hidden || presentation.layout === FOOTER_LAYOUT.Compact;
  const globalWidth = footerGlobalWidth({ width, summary: presentation.globalCompact, compact });
  const localWidth = width - globalWidth;
  const rtl = presentation.direction === I18N_TEXT_DIRECTION.Rtl;
  paintLocalObservation(surface, { ...presentation.focused, x: rtl ? globalWidth : 0 }, localWidth, options);
  if (compact) paintLine(
    surface,
    fitLine(`${GAP}${presentation.globalCompact}`, globalWidth),
    { row: LOCAL_ROW, x: rtl ? 0 : localWidth, width: globalWidth },
    background
  );
}
function paintPaneStatuses(surface, options) {
  for (const observation of options.presentation.surfaces) {
    const inset = observation.x > 0 ? 1 : 0;
    if (inset > 0) paintLine(surface, PANE_DIVIDER, { row: LOCAL_ROW, x: observation.x, width: inset }, options.background);
    paintLocalObservation(surface, { ...observation, x: observation.x + inset }, observation.width - inset, options);
  }
}
function paintLocalObservation(surface, observation, width, options) {
  const text = localObservationLine(observation, width, options.presentation.direction);
  paintLine(surface, text, { row: LOCAL_ROW, x: observation.x, width }, options.background);
  if (observation.active) emphasizeFooterPhrases(
    surface,
    { row: LOCAL_ROW, x: observation.x, width },
    [observation.label],
    options.presentation.activeToken
  );
  emphasizeFooterPhrases(
    surface,
    { row: LOCAL_ROW, x: observation.x, width },
    [observation.emphasis ?? "", observation.detailEmphasized ? observation.detail : ""].filter(Boolean),
    options.presentation.normalToken
  );
}
function paintCommand(surface, options) {
  if (options.command == null) return;
  const compact = options.presentation.layout === FOOTER_LAYOUT.Compact;
  const globalWidth = footerGlobalWidth({ width: options.width, summary: options.presentation.globalCompact, compact });
  const command = renderWorkspaceCommandLineFooter(options.command, options.width - globalWidth, options.presentation.normalToken);
  const rtl = options.presentation.direction === I18N_TEXT_DIRECTION.Rtl;
  for (let x = 0; x < command.width; x += 1) {
    surface.set(x + (rtl ? globalWidth : 0), LOCAL_ROW, command.get(x, LOCAL_ROW));
  }
  if (compact) {
    paintLine(
      surface,
      `${GAP}${options.presentation.globalCompact}`,
      { row: LOCAL_ROW, x: rtl ? 0 : options.width - globalWidth, width: globalWidth },
      options.background
    );
  }
}
function paintLine(surface, text, bounds, token) {
  const { row, x, width } = bounds;
  const line = stringToSurface(fitLine(text, width), width, ONE_ROW2);
  for (let column = 0; column < line.width; column += 1) {
    const cell = line.get(column, 0);
    line.set(column, 0, { ...cell, fg: token.fg, fgRGB: token.fgRGB, bg: token.bg, bgRGB: token.bgRGB });
  }
  surface.blit(line, x, row);
}
function joinFooterSides(left, right, width, direction = I18N_TEXT_DIRECTION.Ltr) {
  if (right.length === 0) return direction === I18N_TEXT_DIRECTION.Rtl ? fitRight(left, width) : clipToWidth2(left, width);
  const rightWidth = Math.min(visibleLineLength(right), halfFooterWidth(width));
  const leftWidth = Math.max(0, width - rightWidth - GAP.length);
  return direction === I18N_TEXT_DIRECTION.Rtl ? `${fitLine(right, rightWidth)}${GAP}${fitRight(left, leftWidth)}` : `${fitLine(left, leftWidth)}${GAP}${clipToWidth2(right, rightWidth)}`;
}
function localObservationLine(observation, width, direction) {
  const detailWidth = Math.min(visibleLineLength(observation.detail), halfFooterWidth(width));
  const gapWidth = detailWidth === 0 ? 0 : GAP.length;
  const prefix = [observation.label, observation.emphasis].filter(Boolean).join(" ");
  const identityWidth = Math.max(0, width - detailWidth - gapWidth - visibleLineLength(prefix) - 1);
  const identity = clipFooterIdentity(observation.identity, identityWidth);
  return joinFooterSides(`${prefix} ${identity}`.trimEnd(), observation.detail, width, direction);
}
var GRAPHEMES2 = new Intl.Segmenter(void 0, { granularity: "grapheme" });
function clipFooterIdentity(identity, width) {
  if (width <= 0) return "";
  if (visibleLineLength(identity) <= width) return identity;
  const characters = Array.from(GRAPHEMES2.segment(identity), ({ segment }) => segment);
  while (characters.length > 0 && visibleLineLength(characters.join("")) > width - 1) characters.shift();
  return `\u2026${characters.join("")}`;
}
function paintFilter(surface, options) {
  const input = options.presentation.filterInput;
  if (input == null) return;
  const compact = options.presentation.hidden || options.presentation.layout === FOOTER_LAYOUT.Compact;
  const globalWidth = footerGlobalWidth({ width: options.width, summary: options.presentation.globalCompact, compact });
  const width = options.width - globalWidth;
  const rtl = options.presentation.direction === I18N_TEXT_DIRECTION.Rtl;
  surface.blit(renderFileSearchInput({ ...input, label: FILE_FILTER_PROMPT_LABEL, width }), rtl ? globalWidth : 0, LOCAL_ROW);
  if (globalWidth > 0) paintLine(
    surface,
    `${GAP}${options.presentation.globalCompact}`,
    { row: LOCAL_ROW, x: rtl ? 0 : width, width: globalWidth },
    options.background
  );
}
function paintGlobalEmphasis(surface, options) {
  const row = surface.height - 1;
  emphasizeFooterPhrases(surface, { row, x: 0, width: options.width }, options.presentation.globalEmphasis, options.presentation.normalToken);
  if (options.presentation.filterInput != null && row !== LOCAL_ROW) {
    emphasizeFooterPhrases(
      surface,
      { row: LOCAL_ROW, x: halfFooterWidth(options.width), width: options.width - halfFooterWidth(options.width) },
      options.presentation.globalEmphasis,
      options.presentation.normalToken
    );
  }
}
function fitRight(text, width) {
  const clipped = clipToWidth2(text, width);
  return `${" ".repeat(Math.max(0, width - visibleLineLength(clipped)))}${clipped}`;
}

// src/ui/workspace-footer-presentation.ts
function workspaceFooterPresentation(model) {
  const layout = resolveWorkspaceLayout(model.columns, model.fileDrawerProgress, model.graftDrawerProgress);
  const surfaces = [
    paneObservation(model, FocusPanes.Files, layout.fileDrawer),
    paneObservation(model, FocusPanes.Editor, layout.viewer),
    paneObservation(model, FocusPanes.Graft, layout.graftDrawer)
  ].filter((surface) => surface.width > 0);
  const overlay = focusedOverlay(model);
  const focused = overlay ?? surfaces.find((surface) => surface.active) ?? paneObservation(model, FocusPanes.Editor, layout.viewer);
  return {
    layout: model.footerLayout,
    surfaces: overlay == null ? surfaces : overlaySurfaces(surfaces, overlay),
    focused,
    ...footerGlobalObservation(model),
    workspace: displayFilepath(model.workspaceRoot, model),
    direction: model.i18n.direction,
    activeToken: filledSelectionToken(model.jeditTheme),
    normalToken: model.jeditTheme.surface.footer,
    mutedToken: mutedFooterToken(model),
    filterInput: fileSearchHasFocus(model) ? fileSearchInputOptions(model, model.columns) : void 0,
    hidden: !model.footerVisible
  };
}
var OVERLAY_COPY = Object.freeze({
  StartupTitle: FOOTER_COPY.StartupTitle,
  SettingsMode: FOOTER_COPY.Settings,
  LeaderCapture: FOOTER_COPY.LeaderCapture
});
function focusedOverlay(model) {
  if (model.startupFileModalOpen) return {
    label: model.i18n.t(OVERLAY_COPY.StartupTitle).toUpperCase(),
    identity: displayFilepath(model.cwd, model),
    detail: "",
    active: true,
    x: 0,
    width: model.columns
  };
  if (!model.settingsOpen) return void 0;
  const row = settingsRows(model)[model.settingsFocusIndex];
  const detail = model.leaderCaptureActive === true ? model.i18n.t(OVERLAY_COPY.LeaderCapture) : row?.valueLabel ?? "";
  return {
    label: model.i18n.t(OVERLAY_COPY.SettingsMode).toUpperCase(),
    identity: row?.label ?? "",
    detail,
    active: true,
    x: 0,
    width: resolveSettingsDrawerWidth(model.columns)
  };
}
function overlaySurfaces(surfaces, overlay) {
  return [overlay, ...surfaces.flatMap((surface) => {
    const x = Math.max(surface.x, overlay.x + overlay.width);
    const width = surface.x + surface.width - x;
    return width > 0 ? [{ ...surface, x, width, active: false }] : [];
  })];
}
function mutedFooterToken(model) {
  const comment = model.jeditTheme.source.get(JEDIT_SOURCE_TOKEN.Comment);
  return { ...model.jeditTheme.surface.footer, fg: comment?.fg, fgRGB: comment?.fgRGB };
}
function paneObservation(model, pane, bounds) {
  const facts = footerSurfaceObservation(model, pane);
  return { ...facts, ...bounds, identity: facts.identityIsPath ? displayFilepath(facts.identity, model) : facts.identity };
}

// src/ui/workspace-footer-posture-line.ts
var FOOTER_LINE_HEIGHT2 = 1;
var FOOTER_ORIGIN2 = 0;
var FOOTER_PRIMARY_ROW2 = 0;
var FOOTER_POSTURE_GAP = 1;
function editorFooterPostureFits(editorPath, textPosture, width) {
  const posture = editorFooterPostureText(textPosture);
  return visibleLineLength(editorPath) + FOOTER_POSTURE_GAP + visibleLineLength(posture) <= width;
}
function rightAlignedEditorPostureLineSurface(editorPath, textPosture, width, background) {
  const surface = createSurface(width, FOOTER_LINE_HEIGHT2);
  fillSurface3(surface, background);
  const posture = editorFooterPostureText(textPosture);
  const postureWidth = visibleLineLength(posture);
  const pathWidth = Math.max(0, width - postureWidth - FOOTER_POSTURE_GAP);
  const pathLine = stringToSurface(fitLine(editorPath, pathWidth), pathWidth, FOOTER_LINE_HEIGHT2);
  const postureLine = stringToSurface(posture, postureWidth, FOOTER_LINE_HEIGHT2);
  applyBackground(pathLine, background);
  applyBackground(postureLine, background);
  surface.blit(pathLine, FOOTER_ORIGIN2, FOOTER_PRIMARY_ROW2);
  surface.blit(postureLine, width - postureLine.width, FOOTER_PRIMARY_ROW2);
  return { surface, x: FOOTER_ORIGIN2 };
}
function editorFooterPostureText(textPosture) {
  return `[${textPosture}]`;
}

// src/ui/workspace-footer-line-surface.ts
var FOOTER_LINE_HEIGHT3 = 1;
var FOOTER_ORIGIN3 = 0;
var MIN_FOOTER_CONTENT_WIDTH2 = 1;
function fillFooterSurface(surface, token) {
  fillSurface3(surface, token);
}
function footerLineSurface2(text, width, background, direction) {
  const content = footerLineContent2(text, width);
  const contentWidth = Math.max(MIN_FOOTER_CONTENT_WIDTH2, Math.min(width, visibleLineLength(content)));
  const lineSurface2 = stringToSurface(fitLine(content, contentWidth), contentWidth, FOOTER_LINE_HEIGHT3);
  applyBackground(lineSurface2, background);
  return {
    surface: lineSurface2,
    x: direction === I18N_TEXT_DIRECTION.Rtl ? width - lineSurface2.width : FOOTER_ORIGIN3
  };
}
function footerSecondaryLineSurface(state, fallbackText, width, background) {
  return shouldRightAlignEditorPosture(state, width) ? rightAlignedEditorPostureLineSurface(
    state.editorPath,
    state.textPosture,
    width,
    background
  ) : footerLineSurface2(
    secondaryFallbackText(state, fallbackText, width),
    width,
    background,
    state.direction
  );
}
function shouldRightAlignEditorPosture(state, width) {
  return state.direction !== I18N_TEXT_DIRECTION.Rtl && state.rightAlignPosture && state.editorPath != null && state.textPosture != null && editorFooterPostureFits(state.editorPath, state.textPosture, width);
}
function secondaryFallbackText(state, fallbackText, width) {
  if (state.rightAlignPosture && state.editorPath != null && state.textPosture != null && !editorFooterPostureFits(state.editorPath, state.textPosture, width)) {
    return state.editorPath;
  }
  return fallbackText;
}
function footerLineContent2(text, width) {
  const clipped = clipToWidth2(text, width).trimEnd();
  return clipped.length > 0 ? clipped : " ";
}

// src/ui/workspace-chrome.ts
var FOOTER_ROWS2 = 2;
var FOOTER_PRIMARY_ROW3 = 0;
var FOOTER_SECONDARY_ROW2 = 1;
var FOOTER_ORIGIN4 = 0;
var FOOTER_MODE_BROWSE = "browse";
var FOOTER_MODE_INSERT = "insert";
var FOOTER_MODE_NORMAL = "normal";
var FOOTER_MODE_PREVIEW = "preview";
var FOOTER_MODE_SETTINGS = "settings";
var FOOTER_MODE_FILES = "files";
var FOOTER_MODE_GRAFT = "graft";
var FOOTER_CONTEXT_SETTINGS = "footer.context.settings";
var FOOTER_CONTEXT_GRAFT_EMPTY = "footer.context.graft_empty";
var DrawerModeKeys = Object.freeze({
  [DrawerKinds.Files]: FOOTER_MODE_FILES,
  [DrawerKinds.Graft]: FOOTER_MODE_GRAFT
});
var EditorModeKeys = Object.freeze({
  [EditorModes.Insert]: FOOTER_MODE_INSERT,
  [EditorModes.Normal]: FOOTER_MODE_NORMAL
});
var FooterHintKeys = Object.freeze({
  TypeFilter: "type_filter",
  SlashFilter: "slash_filter",
  ArrowsSelect: "arrows_select",
  JkMove: "j_k_move",
  EnterChange: "enter_change",
  F2Close: "f2_close",
  EscClose: "esc_close",
  JkScroll: "j_k_scroll",
  F3Source: "f3_source",
  F3Preview: "f3_preview",
  TextInput: "text_input",
  EscNormal: "esc_normal",
  CtrlSSave: "ctrl_s_save",
  TabFocus: "tab_focus",
  TabIndent: "tab_indent",
  CtrlBFiles: "ctrl_b_files",
  CtrlGGraft: "ctrl_g_graft",
  EnterOpen: "enter_open",
  BackspaceUp: "backspace_up",
  CtrlBClose: "ctrl_b_close",
  EnterJump: "enter_jump",
  RRefresh: "r_refresh",
  CtrlGClose: "ctrl_g_close",
  IInsert: "i_insert",
  OOpenLine: "o_open_line",
  CcLine: "cc_line",
  CwWord: "cw_word",
  CeWordEnd: "ce_word_end",
  C0Start: "c0_start",
  CEnd: "c_end",
  DdLine: "dd_line",
  DwWord: "dw_word",
  DeWordEnd: "de_word_end",
  D0Start: "d0_start",
  DEnd: "d_end",
  YyLine: "yy_line",
  YwWord: "yw_word",
  YeWordEnd: "ye_word_end",
  Y0Start: "y0_start",
  YEnd: "y_end",
  GgTop: "gg_top",
  EscCancel: "esc_cancel"
});
var LEADER_CAPTURE_FOOTER_KEY = LEADER_SETTINGS_COPY.Capture;
function activeWorkspaceTitle(state) {
  if (state.editorPath != null) {
    const mark = state.editorDirty ? " *" : "";
    return `${posixBasename(state.editorPath)}${mark}`;
  }
  if (state.selectedEntry?.kind === FileEntryKinds.File) {
    return state.selectedEntry.name;
  }
  return displayName(state.cwd);
}
function centerLine(text, width) {
  const clipped = clipToWidth2(text, width);
  const visible = [...clipped].length;
  if (visible >= width) {
    return clipped;
  }
  const left = Math.floor((width - visible) / 2);
  const right = width - visible - left;
  return `${" ".repeat(left)}${clipped}${" ".repeat(right)}`;
}
function renderWorkspaceFooter(state, width, background) {
  if (state.footerPresentation != null) return renderFooterLayout({
    presentation: state.footerPresentation,
    width,
    background,
    command: state.commandLine?.active ? {
      i18n: state.i18n,
      commandLine: state.commandLine,
      contextLine: workspaceCommandLineFooterHintLine(state.i18n),
      commandLineError: state.commandLineError
    } : void 0
  });
  const surface = createSurface(width, FOOTER_ROWS2);
  fillFooterSurface(surface, background);
  if (width <= FOOTER_ORIGIN4) {
    return surface;
  }
  if (state.commandLine?.active === true) {
    return renderWorkspaceCommandLineFooter(
      { i18n: state.i18n, commandLine: state.commandLine, contextLine: workspaceCommandLineFooterHintLine(state.i18n), commandLineError: state.commandLineError },
      width,
      background
    );
  }
  const [primary, secondary] = workspaceFooterLines(state);
  const primaryLine = footerLineSurface2(primary, width, background, state.i18n.direction);
  const secondaryLine = footerSecondaryLineSurface(
    {
      direction: state.i18n.direction,
      rightAlignPosture: !state.settingsOpen && activeDrawerKind(state) == null,
      editorPath: state.editorPath,
      textPosture: state.textPosture
    },
    secondary,
    width,
    background
  );
  surface.blit(primaryLine.surface, primaryLine.x, FOOTER_PRIMARY_ROW3);
  surface.blit(secondaryLine.surface, secondaryLine.x, FOOTER_SECONDARY_ROW2);
  return surface;
}
function workspaceFooterLines(state) {
  if (state.commandLine?.active === true) {
    return [`:${state.commandLine.input}`, workspaceCommandLineFooterHintLine(state.i18n)];
  }
  const modeKey = interactionModeKey(state);
  const modeLabel = state.i18n.t(`footer.mode.${modeKey}`).toUpperCase();
  const detail = footerDetail(state);
  const position = footerCursorPosition(state);
  const primary = footerPrimaryLine(modeLabel, position, detail);
  const secondary = footerContextLine(state);
  return [primary, secondary];
}
function footerPrimaryLine(modeLabel, position, detail) {
  const prefix = position == null ? modeLabel : `${modeLabel} ${position}`;
  return detail.length > 0 ? `${prefix} ${detail}` : prefix;
}
function interactionModeKey(state) {
  if (state.settingsOpen) {
    return FOOTER_MODE_SETTINGS;
  }
  const drawerMode = activeDrawerModeKey(state);
  if (drawerMode != null) {
    return drawerMode;
  }
  return previewModeActive(state) ? FOOTER_MODE_PREVIEW : editorModeKey(state);
}
function activeDrawerModeKey(state) {
  const kind = activeDrawerKind(state);
  return kind == null ? void 0 : DrawerModeKeys[kind];
}
function previewModeActive(state) {
  return state.viewMode === ViewModes.Preview && state.markdownPreviewActive;
}
function editorModeKey(state) {
  return state.editorMode == null ? FOOTER_MODE_BROWSE : EditorModeKeys[state.editorMode];
}
function footerDetail(state) {
  const t = footerHintTranslator(state);
  if (state.settingsOpen && state.leaderCaptureActive) {
    return state.i18n.t(LEADER_CAPTURE_FOOTER_KEY);
  }
  if (state.settingsOpen) {
    return footerHints([t(FooterHintKeys.JkMove), t(FooterHintKeys.EnterChange), t(FooterHintKeys.F2Close), t(FooterHintKeys.EscClose)]);
  }
  return activeFooterDetail(state, t) ?? footerHints([
    focusHint(state, t),
    t(FooterHintKeys.CtrlBFiles),
    t(FooterHintKeys.CtrlGGraft)
  ]);
}
function activeFooterDetail(state, t) {
  const drawerDetail = activeDrawerFooterDetail(state, t);
  if (drawerDetail != null) {
    return drawerDetail;
  }
  if (previewModeActive(state)) {
    return footerHints(previewFooterHints(state, t));
  }
  return editorFooterDetail(state, t);
}
function activeDrawerFooterDetail(state, t) {
  const kind = activeDrawerKind(state);
  return kind == null ? void 0 : drawerFooterDetail(state, kind, t);
}
function editorFooterDetail(state, t) {
  if (state.editorMode === EditorModes.Insert) {
    return footerHints(insertModeFooterHints(state, t));
  }
  return state.editorMode === EditorModes.Normal ? normalFooterDetail(state, t) : void 0;
}
function footerCursorPosition(state) {
  const position = state.editorCursorPosition;
  return state.settingsOpen || state.editorMode == null || position == null ? void 0 : `${position.line}:${position.col}`;
}
function footerHintTranslator(state) {
  return (key) => state.i18n.t(`footer.hints.${key}`);
}
function drawerFooterDetail(state, kind, t) {
  if (kind === DrawerKinds.Files) {
    return footerHints(fileDrawerFooterHints(state, t));
  }
  return footerHints(graftDrawerFooterHints(state, t));
}
function normalFooterDetail(state, t) {
  const pending = state.pendingNormal;
  if (pending != null) {
    return pendingNormalFooterDetail(pending, t);
  }
  const previewHint = state.markdownPreviewActive ? t(FooterHintKeys.F3Preview) : t(FooterHintKeys.CtrlSSave);
  return footerHints([state.commandSummary, t(FooterHintKeys.IInsert), t(FooterHintKeys.OOpenLine), previewHint, focusHint(state, t)]);
}
function pendingNormalFooterDetail(pending, t) {
  if (pending === PendingNormals.Change) {
    return chordFooterHints("c", changeFooterHints(t));
  }
  if (pending === PendingNormals.Delete) {
    return chordFooterHints("d", deleteFooterHints(t));
  }
  if (pending === PendingNormals.Yank) {
    return chordFooterHints("y", yankFooterHints(t));
  }
  return chordFooterHints("g", [t(FooterHintKeys.GgTop), t(FooterHintKeys.EscCancel)]);
}
function previewFooterHints(state, t) {
  return [
    t(FooterHintKeys.JkScroll),
    t(FooterHintKeys.F3Source),
    focusHint(state, t),
    t(FooterHintKeys.CtrlBFiles),
    t(FooterHintKeys.CtrlGGraft)
  ];
}
function fileDrawerFooterHints(state, t) {
  return [
    t(state.fileSearchEditing ? FooterHintKeys.TypeFilter : FooterHintKeys.JkMove),
    t(state.fileSearchEditing ? FooterHintKeys.EscNormal : FooterHintKeys.SlashFilter),
    state.fileSearchEditing ? void 0 : t(FooterHintKeys.EnterOpen),
    t(FooterHintKeys.CtrlBClose),
    focusHint(state, t)
  ];
}
function graftDrawerFooterHints(state, t) {
  return [
    t(FooterHintKeys.JkMove),
    t(FooterHintKeys.EnterJump),
    t(FooterHintKeys.RRefresh),
    t(FooterHintKeys.CtrlGClose),
    focusHint(state, t)
  ];
}
function insertModeFooterHints(state, t) {
  return [t(FooterHintKeys.TextInput), t(FooterHintKeys.EscNormal), t(FooterHintKeys.CtrlSSave), insertTabHint(state, t)];
}
function changeFooterHints(t) {
  return [t(FooterHintKeys.CcLine), t(FooterHintKeys.CwWord), t(FooterHintKeys.CeWordEnd), t(FooterHintKeys.C0Start), t(FooterHintKeys.CEnd)];
}
function deleteFooterHints(t) {
  return [t(FooterHintKeys.DdLine), t(FooterHintKeys.DwWord), t(FooterHintKeys.DeWordEnd), t(FooterHintKeys.D0Start), t(FooterHintKeys.DEnd)];
}
function yankFooterHints(t) {
  return [t(FooterHintKeys.YyLine), t(FooterHintKeys.YwWord), t(FooterHintKeys.YeWordEnd), t(FooterHintKeys.Y0Start), t(FooterHintKeys.YEnd)];
}
function footerContextLine(state) {
  if (state.settingsOpen) {
    return state.i18n.t(FOOTER_CONTEXT_SETTINGS);
  }
  const drawerContext = activeDrawerContextLine(state);
  if (drawerContext != null) {
    return drawerContext;
  }
  if (state.editorPath != null) {
    return editorFooterContextLine(state.editorPath, state.textPosture);
  }
  return state.cwd;
}
function activeDrawerContextLine(state) {
  const kind = activeDrawerKind(state);
  if (kind === DrawerKinds.Files) return state.selectedEntry?.path ?? state.cwd;
  if (kind === DrawerKinds.Graft) return graftFooterContextLine(state);
  return void 0;
}
function activeDrawerKind(state) {
  if (state.focusPane === FocusPanes.Files && state.fileDrawerOpen) {
    return DrawerKinds.Files;
  }
  if (state.focusPane === FocusPanes.Graft && state.graftDrawerOpen) {
    return DrawerKinds.Graft;
  }
  return void 0;
}
function editorFooterContextLine(editorPath, textPosture) {
  return textPosture == null ? editorPath : `${editorPath} [${textPosture}]`;
}
function graftFooterContextLine(state) {
  if (state.graftSelection != null && state.graftPath != null) {
    return `${state.graftPath}:${state.graftSelection.startLine} ${state.graftSelection.kind} ${state.graftSelection.name}`;
  }
  if (state.graftPath != null) {
    return state.graftPath;
  }
  return state.i18n.t(FOOTER_CONTEXT_GRAFT_EMPTY);
}
function displayName(path) {
  const name = posixBasename(path);
  return name.length > 0 ? name : path;
}
function footerHasFocusablePeers(state) {
  return hasFocusablePeers({
    fileDrawerOpen: state.fileDrawerOpen,
    graftDrawerOpen: state.graftDrawerOpen,
    hasEditor: state.editorPath != null,
    focusPane: state.focusPane
  });
}
function focusHint(state, t) {
  return footerHasFocusablePeers(state) ? t(FooterHintKeys.TabFocus) : void 0;
}
function insertTabHint(state, t) {
  return footerHasFocusablePeers(state) ? t(FooterHintKeys.TabFocus) : t(FooterHintKeys.TabIndent);
}
function footerHints(parts) {
  const filtered = parts.filter((part) => part != null && part.trim().length > 0);
  return `[${filtered.join(" \xB7 ")}]`;
}
function chordFooterHints(chord, suggestions) {
  return `${chord} [${suggestions.join(" \xB7 ")}]`;
}

// src/ui/workspace-focus-edge.ts
var MIN_EDGE_HEIGHT = 0;
function paintActivePaneEdge(surface, layout, state, token, bounds) {
  const x = activePaneEdgeX(layout, state);
  if (x == null || x < 0 || x >= surface.width || token.char == null || token.char.length === 0) {
    return;
  }
  const top = Math.max(0, bounds.top);
  const bottom = Math.min(surface.height, top + Math.max(MIN_EDGE_HEIGHT, bounds.height));
  for (let y = top; y < bottom; y += 1) {
    const cell = surface.get(x, y);
    surface.set(x, y, {
      ...cell,
      char: token.char,
      ...edgeStyle(cell, token),
      empty: false
    });
  }
}
function activePaneEdgeX(layout, state) {
  if (state.focusPane === FocusPanes.Files) {
    return visiblePaneEdgeX({ visible: state.fileDrawerOpen, width: layout.fileDrawer.width, x: layout.fileDrawer.x });
  }
  if (state.focusPane === FocusPanes.Graft) {
    return visiblePaneEdgeX({ visible: state.graftDrawerOpen, width: layout.graftDrawer.width, x: layout.graftDrawer.x });
  }
  return visiblePaneEdgeX({ visible: state.hasEditor, width: layout.viewer.width, x: layout.viewer.x });
}
function visiblePaneEdgeX(options) {
  return options.visible && options.width > 0 ? options.x : void 0;
}
function edgeStyle(cell, token) {
  return {
    fg: token.fg ?? cell.fg,
    bg: token.bg ?? cell.bg,
    fgRGB: token.fgRGB ?? cell.fgRGB,
    bgRGB: token.bgRGB ?? cell.bgRGB,
    modifiers: token.modifiers == null ? cell.modifiers : [...token.modifiers]
  };
}

// src/ui/file-preview-syntax.ts
function paintPreviewSyntax(surface, lines, highlight, options) {
  lines.slice(0, options.height).forEach((line, row) => paintSyntaxLine(surface, line, row, highlight, options));
}
function paintSyntaxLine(surface, line, row, highlight, options) {
  let column = 0;
  let sourceColumn = 0;
  for (const grapheme of segmentGraphemes(line)) {
    const width = visibleLineLength(grapheme);
    const style = sourceHighlightStyleAt(highlight?.spans ?? [], row, sourceColumn, options.theme);
    for (let cell = 0; cell < width && column + cell < options.width; cell += 1) {
      const x = options.x + column + cell;
      const y = options.y + row;
      surface.set(x, y, { ...surface.get(x, y), ...style });
    }
    sourceColumn += grapheme.length;
    column += width;
    if (column >= options.width) break;
  }
}

// src/ui/jim-logo-frame-data.ts
var JIM_LOGO_FRAME_SIZE = 192;
var JIM_LOGO_PALETTE = [
  [0, 0, 0],
  [216, 216, 216],
  [120, 120, 120],
  [0, 72, 216],
  [48, 48, 48],
  [0, 72, 192],
  [0, 24, 72],
  [0, 0, 24],
  [24, 24, 24],
  [0, 24, 48],
  [72, 72, 72],
  [168, 168, 168],
  [96, 96, 96],
  [0, 48, 144],
  [0, 48, 120]
];
var JIM_LOGO_PACKED_INDICES = [
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREQAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERERAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABEREREAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREX",
  "cREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAERF2/hERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAABERdG9OEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERERERERERERERERERERERERER",
  "EREREREREREREREREREREYqqiqoRERERERERERERERERERERERERERERERERERERERERERERERERERERERAAAAAAAAAAAAAAAAAAARERERERERERERERERER",
  "EREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREAAAAAAAAAAAAAAAAAERERERERERER",
  "EREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREREQAAAAAAAAAAAAAAABERER",
  "ERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERAAAAAAAAAAAA",
  "AAARERGZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZEREREAAA",
  "AAAAAAAAAAARERk8zMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzM",
  "mREREQAAAAAAAAAAAAEREZMiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiu5EREQAAAAAAAAAAAAERGbIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIis7kREQAAAAAAAAAAAAERFcIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiszkREQAAAAAAAAAAAAERFcIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiszkREQAAAAAAAAAAAAERFcIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiszkREQAAAAAAAAAAAAERFcIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiszkREQAAAAAAAAAAAAERFcIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiszkREQAAAAAAAAAAAAERFcIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiszkREQAAAAAAAAAAAAERFcIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiszkREQAAAAAAAAAAAAERFcIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIsszkREQAAAAAAAAAAAAERFcIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiLLMzkREQAAAAAAAAAAAAERFcIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiLMzMzMzMzMzMzMzMzMzMzMzMzMzMzMyzMzkREQAAAAAAAAAAAAERFcIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiJd3d3d3d3d3d3d3d3d3d3d3d3d3d3d0zMzkREQAAAAAAAAAA",
  "AAEREZwiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiKzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMzM5EREQAA",
  "AAAAAAAAAAERERnCIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiKzMzMzMzMzMzMzMzMzMzMzMzMzMzMzMz",
  "OREREQAAAAAAAAAAAAARERGVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVVm7u7u7u7siIiIiIiIiIiIiIiIiIiJTMzM9lVVVVVVVVVVVVVVVVV",
  "VVVVVVVVkREREAAAAAAAAAAAAAABERERERERERERERERERERERERERERERERERERERERERERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9ERERERERER",
  "ERERERERERERERERERERAAAAAAAAAAAAAAAAERERERERERERERERERERERERERERERERERERERERERERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9ER",
  "EREREREREREREREREREREREREREQAAAAAAAAAAAAAAAAARERERERERERERERERERERERERERERERERERERERERERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIi",
  "KzMzM9EREREREREREREREREREREREREREREAAAAAAAAAAAAAAAAAABERERERERERERERERERERERERERERERERERERERERERERERUzMzMzMzUiIiIiIiIiIi",
  "IiIiIiIiKzMzM9ERERERERERERERERERERERERERERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERdEREoREXZHERERERUzMzMzMzUiIi",
  "IiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREXRERKEREXZHERERERUzMz",
  "MzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERF0REShEREXZHER",
  "ERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERdEREeH",
  "d3d/ZOd3ehERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAR",
  "EXRERHdERERERERETxERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAERF0RER3RERERERERETxERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAABERdEREoREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAREXRERKEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAERF0RERxEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERdEREdxEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREXRERHdhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERF0RER6RhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERdEREeORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9ER",
  "EQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREXRERHGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIi",
  "KzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERF0RERxGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIi",
  "IiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERdEREcRGORhEREREREXZHERERERUzMzMzMzUiIi",
  "IiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREXRERHERGORhEREREREXZHERERERUzMz",
  "MzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERF0RER4d3d+Rqd3d3d3evZPp3",
  "ehERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9ERERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERdEREd0RERERERERE",
  "RERERERETxERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREXRERHdERE",
  "RERERERERERERERETxERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERF0",
  "RERxiIiIGORhiIiIiIgXZHGIgRERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9ERERERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAABERdEREcRERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREfEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAREXRERHERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREW4REQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAERF0RERxERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREWThERAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAABERdEREeBERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREWROEREAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREXRERHehERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREWRE4REQAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERF0RER3ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREaZEThER",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERdEREeGShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9ER",
  "ERpkROEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREXRERHF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIi",
  "KzMzM9ERERGmRE4REQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERF0RERxF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIi",
  "IiIiIiIiKzMzM9EREREaZEThERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERdEREcRF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIi",
  "IiIiIiIiIiIiIiIiKzMzM9ERERERpkROEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREXRERHiqr2R6qqqqqqp+RqqqqqqqqvZPqqqBERUzMz",
  "MzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREaqqimRE4REQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERGkRER3ZmZkRmZmZmZmZkRGZmZmZmZmRGZm",
  "bxERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREWZmZ3ZEThERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERpEREd0RERERERERERERERERERE",
  "RERERERETxERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREWRERndkROEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREaRERHiqqqr2R6qqqqqq",
  "quRoqqqqqqqvZPiqqBERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREaqqqqimRE4REQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERGkRERxERERF2",
  "ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREXZEThERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABERpERE",
  "cRERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREadkROEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AREaRERHERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREXd2RE4REQAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAARGkRERxERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfZ6ZEThERAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAERpEREcRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRhpkROEREAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAABEaRERPoRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIGmRE4R",
  "EQAAAAAAAAAAAAAAAAAAAAAAAAAAAAARGkRER3YRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREf",
  "RIEaZEThERAAAAAAAAAAAAAAAAAAAAAAAAAAAAERpEREekYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9ER",
  "EREREREfRIERpkROEREAAAAAAAAAAAAAAAAAAAAAAAAAABEaRERHjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIi",
  "KzMzM9EREREREREfRIERGmRE4REQAAAAAAAAAAAAAAAAAAAAAAAAARGkRERxjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIi",
  "IiIiIiIiKzMzM9EREREREREfRIEREaZEThERAAAAAAAAAAAAAAAAAAAAAAAAERpEREeIfkaKqqqqqqj2R4qqqqqqiuRoqqqqqqqPZPiqqBERUzMzMzMzUiIi",
  "IiIiIiIiIiIiIiIiKzMzM9EREYqqqqqvRHiqqIpkROEREAAAAAAAAAAAAAAAAAAAAAABEaRERPpmZkRmZmZmZmZkRmZmZmZmZmRGZmZmZmZmRGZmbxERUzMz",
  "MzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREeZmZmZmRGZmZud2RE4REQAAAAAAAAAAAAAAAAAAAAARGkRET6RERERERERERERERERERERERERERERERERERERE",
  "TxERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREWREREREREREREb3ZEThERAAAAAAAAAAAAAAAAAAAAERpEREeHd39kZ3d3d3d3fkT3d3d3d3d+Rnd3d3",
  "d3d/ZPd3ehERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREXd3d3d+RPd3d3d4dkROEREAAAAAAAAAAAAAAAAAABEaRERHERERjkYRERERERF2ShERERER",
  "EfRhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREXRIERERERGmRE4REQAAAAAAAAAAAAAAAAARGkRERxERERjkYRERERERF2",
  "ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREaZEThERAAAAAAAAAAAAAAAAERpEREcRERERjkYR",
  "ERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREYdkROEREAAAAAAAAAAAAAABEaRERHER",
  "ERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREYd2RE4REQAAAAAAAAAAAAAR",
  "GkRERxERERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREa/3ZEThERAAAAAA",
  "AAAAAAERpEREcRERERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREa5npkRO",
  "EREAAAAAAAAAABEaRERPgRERERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIERERER",
  "Ea5PGmRE4REQAAAAAAAAARGkRET6gRERERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREf",
  "RIEREREREa5OEaZEThERAAAAAAAAERpERE+kgRERERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9ER",
  "EREREREfRIEREREREa5OERpkROEREAAAAAABEaRERHhEgRERERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIi",
  "KzMzM9EREREREREfRIEREREREY5OERGmRE4REQAAAAARGkRERx9EqIiIiIiIrkaIiIiIiIj2R4iIiIiIiuRoiIiIiIiHZPiIiBERUzMzMzMzUiIiIiIiIiIi",
  "IiIiIiIiKzMzM9EREYiIiIiPRKiIiIiIiK5GiIgaRETxERAAAAERF3d3ePZE7u7u7u7u5kbu7u7u7u5kTu7u7u7u7mRO7u7u7u7mRG7u5xERUzMzMzMzUiIi",
  "IiIiIiIiIiIiIiIiKzMzM9EREf7u7u7mRO7u7u7u7uZG7u6qd3cREQAAAAAREWRERoZERERERERERERERERERERERERERERERERERERERERERERETxERUzMz",
  "MzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREWREREREREREREREREREREd0RGgREAAAAAABERZERGhk7///////5kb////////kTv///////2RP///////+ZO//",
  "9xERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREf/////+RP///////+ZG/6dERoERAAAAAAAAERFkREaGgRERERERjkYRERERERF2ShEREREREfRhERER",
  "EREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREXRIEREREREY5OEaREaBEQAAAAAAAAAREWRERogRERERERjkYRERERERF2ShERERER",
  "GORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREa5OGkRGgREAAAAAAAAAABERZERGgRERERERjkYRERERERF2",
  "ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREa5HpERoERAAAAAAAAAAAAERFkREaBERERERjkYR",
  "ERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREa53REaBEQAAAAAAAAAAAAAREWRERoER",
  "ERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREad0RGoREAAAAAAAAAAAAAAB",
  "ERZERGgRERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREYdERqERAAAAAAAA",
  "AAAAAAAAERFkREaBERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIEREREREaREahEQ",
  "AAAAAAAAAAAAAAAAAREWRERoERERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiIiIiIiIiIiIiIiKzMzM9EREREREREfRIERERER",
  "GkRGoREAAAAAAAAAAAAAAAAAABERZERGgRERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIiLMzMzCIiIiIiIiKzMzM9EREREREREf",
  "RIERERERpERqERAAAAAAAAAAAAAAAAAAAAERFkREaBERjkYRERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiIiIjkRERERkyIiIiIiKzMzM9ER",
  "EREREREfRIEREREaREahEQAAAAAAAAAAAAAAAAAAAAAREWRERoiBrkYYiIiIiIF2RxiIiIiIiuRhiIiIiIgXZHGIgRERUzMzMzMzUiIiLRERERERETIiIiIi",
  "KzMzM9EREYiIiIiPRKiIiIGkRGoREAAAAAAAAAAAAAAAAAAAAAABERZERGj/5kb////////kTv///////2RP///////+ZO//9xERUzMzMzMzUiIisRERERER",
  "ERwiIiIiKzMzM9EREf/////+RO///6pERqERAAAAAAAAAAAAAAAAAAAAAAAAERFkREaGRERERERERERERERERERERERERERERERERERETxERUzMzMzMzUiIj",
  "EREVVVVRERUiIiIiKzMzM9EREWRERERERERER6REahEQAAAAAAAAAAAAAAAAAAAAAAAAAREWRERo5kbu7u7u7u5kRu7u7u7u7mRO7u7u7u7mRG7u5xERUzMz",
  "MzMzUiIpERnCIiIsERkiIiIiKzMzM9EREe7u7u7mRO7uekRGoREAAAAAAAAAAAAAAAAAAAAAAAAAABERZERGj0YRERERERF2ShEREREREfRhEREREREXZHER",
  "ERERUzMzMzMzUiLBEZwiIiIjERsiIiIiKzMzM9EREREREREXRIERpERqERAAAAAAAAAAAAAAAAAAAAAAAAAAAAERHkREaGYRERERERF2ShERERERGORhERER",
  "EREXZHERERERUzMzMzMzUiKxEdIiIiIrERMiIiIiKzMzM9EREREREREfRIEaREahEQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREeRERo4RERERERF2ShERERER",
  "GORhEREREREXZHERERERUzMzMzMzUiIREcIiIiIpERwiIiIiKzMzM9EREREREREfRIGkRGoREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABER5ERGgRERERERF2",
  "ShERERERGORhEREREREXZHERERERUzMzMzMzUiMRFSIiIiLBEVIiIiIiKzMzM9EREREREREfRIpERqERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERHkREaB",
  "ERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUisREyIiIiLREdIiIiIiKzMzM9EREREREREfR6REahEQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AREeRERoERERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUsERHCIiIiKREcIiIiIiKzMzM9EREREREREfekRGoREAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAABER5ERGgRERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUsERkiIiIiMRGSIiIiIiKzMzM9EREREREREapERqERAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAERHkREaBERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUsERGzMzM9ERGyIiIiIiKzMzM9EREREREREaREahEQAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAREeRERoERERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUiURERERERERnCIiIiIiKzMzM9ERERERERGkRGoREAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABER5ERGgRERF2ShERERERGORhEREREREXZHERERERUzMzMzMzUixREREREREZwiIiIiIiKzMzM9ERERERERpE",
  "RqERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERHkREaBERF2RxERERERGORhEREREREXZHERERERUzMzMzMzUiLFERERERGcIiIiIiIiKzMzM9ER",
  "EREREaREahEQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREeRERof/fkT3//////f2Rn//////9+ZOf/+hERUzMzMzMzUiIiwzMzMzMiIiIiIiIi",
  "KzMzM9EREX//qkRGoREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABER5ERGhkRERERERERERERERERERERERERETxERUzMzMzMzUiIiIiIiIiIi",
  "IiIiIiIiKzMzM9EREWRPpERqERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERHkREaOZkRmZmZmZmZkRGZmZmZmZmRGZmbxERUzMzMzMzUiIi",
  "IiIiIiIiIiIiIiIiKzMzM9EREWZ6REahEQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREeRERhF2ShEREREREfRhEREREREXZHERERERUzMz",
  "MzMzUiIiIiIiIiIiIiIiIiIiKzMzM9ERERGERGoREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABER5ERGF2ShERERERGORhEREREREXZHER",
  "ERERUzMz1VVVm7u7u7u7uzIiIiwzMzMzNbu709ERERhEb4EREREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERHkREaOShERERERGORhERER",
  "EREXZHERERERUzM7ERERERERERERER0iIjERERERERERGdEREYROERERERERAAAAAAAREREREREREAAAAAAAAAAAAAAAAAAAAAAAAAAAAREeRERoahERERER",
  "GORhEREREREXZHERERERUzM5ERERERERERERERkiIpEREREREREREZEREWThEREREREREAAAAAEREREREREREQAAAAAAAAAAAAAAAAAAAAAAAAAAABER5ERG",
  "ihERERERGORhEREREREXZHERERERUzMxEREREREREREREREiIxEREREREREREREREWYREREREREREQAAABEREREREREREQAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAERHkREaBERERERGORhEREREREXZHERERERUzOxEVzMzMzMzMzLERsiKxEbMzMzMzM1EREREfgRETMzMzORERERERERUzMzMzNRERAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAREeRERhERERERGORhEREREREXZHERERERUzNREV3d3SIiIiIlERMiIREb3dwiIiIisRERERERHCIiIiLBEREREREVIiIiIiLJEREAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAABER5EROERERERGORhEREREREXZHERERERUzORERERFSIiIiLBEZIiwRERERwiIiIiJRERERERMiIiIiIsERERERGcIiIiIiIsEREA",
  "AAAAAAAAAAAREREREREREREREREAERHkRE4RERERGORhEREREREXZHERERERUzNREREREyIiIiLREbIiwREREZIiIiIiIlEREREdIiIiIiIiMRERERnCIiIi",
  "IiIiUREAAAAAAAAAAAEREREREREREREREREQAREeREThERERGORhEREREREXZHERERERUzPRERERHCIiIiKREcIiLREREdIiIiIiIi3d3d0yIiIiIiIiLDMz",
  "MzwiIiIiIiIsEREAAAAAAAAAABEREREREREREREREREREBER5EROERERGORhEREREREXZHERERER0zMz3VERUiIiIiwRGSIiIsMREcIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIjEREAAAAAAAAAAREREREREREREREREREREQERHkRE6Hd3d+Rnd3d3d3d/ZPd3oREZMzMzM5ERMiIiIi0RGyIiIiwRGSIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIlERAAAAAAAAAAERERlVVVVVVVVVVVWRERERAREeREToZEREREREREREREREREoREVMzMzMxERIiIiIikRHCIiIisRHSIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIhERAAAAAAAAABEREZ0zMzMzMzMzMzPVEREREBER5EROhkREREREREREREREROEREbMzMzOxEbIiIiIsERkiIi",
  "IikRHCIiIsu7u7u7u7u7syIiIixVVVVVVVVVVcIiIiIxERAAAAAAAAARERGdMzPd3d3d3d3d3bmREREAERHkRE4RGORhEREREREXZHERERGTMzMzORETIiIi",
  "ItER0iIiIsERkiIiItEREREREREREyIiIi0RERERERERGSIiIiKxERAAAAAAAAARERmzMz0yIiIiIiIiIi1ZEREQAREeREThGORhEREREREXZHERERFTMzMz",
  "MRESIiIiIpERwiIiIrER0iIiIpERERERERERHCIiIikRERERERERHSIiIiKREQAAAAAAAAARERkzM9MiIiIiIiIiIiJVEREQABER5EROGORhEREREREXZHER",
  "ERnTMzMzsRGyIiIiLBEZIiIiIpERwiIiLBERERERERERUiIiIsERERERERERHCIiIiwREQAAAAAAAAABERHTPTIiIiIiIiIiIiI7kRERAAERHkRE4fRhERER",
  "EREXZHERERszMzMzkRHCIiIiLREdIiIiLBEVIiIiLREVURERABERMiIiIjEREAAAAAERkiIiIi0REQAAAAAAAAABERFTO8IiIiIiIiIiIiIrUREREAAREeRE",
  "ToZhEREREREXZhEREVMzMzM9ERkiIiIiKREcIiIiKxEdIiIiKREdkRERABERwiIiIlERAAAAABER0iIiIikREAAAAAAAAAABERGTM9IiIiIiIiIiIiIiWRER",
  "EQABER5EROjhEREREREX8RERGdMzMzM1ER0iIiIiwRGSIiIiIREcIiIiwREbEREQABEZIiIiLBERAAAAABERwiIiIsEREAAAAAAAAAAAEREbM7IiIiIiIiIi",
  "IiIiyZEREREAERHkRE6BEREREREYERERnTMzMzM5ERwiIiIisRHSIiIiMRFSIiIiMRFVEREQAREdIiIiIxERAAAAABEZIiIiItEREAAAAAAAAAAAEREVM9Mi",
  "IiIiIiIiIiIiLJkRERERAREeREThEREREREREREZ0zMzMzPREZIiIiIikRHCIiIisREyIiIiURFREREAAREcIiIiJREQAAAAAREbIiIiIlERAAAAAAAAAAAA",
  "EREZ0zsiIiIiIiIiIiIiIjmRERERERER5EROERERERERERFdMzMzMzNREdIiIiIjERUiIiIiERHCIiIsERGREREAARGSIiIiwREQAAAAARETIiIiLBERAAAA",
  "AAAAAAAAARERUzvCIiIiIiIiIiIiIiyVkREREREREYqogREREREREZUzMzMzMzMREcIiIiIrER0iIiIjERUiIiIjERERERAAERGyIiIiMREQAAAAARESIiIi",
  "IxERAAAAAAAAAAAAARERnTPCIiIiIiIiIiIiIiLFVRERERERERERERERERERldMzMzMzMzsRGSIiIiIhERwiIiIrERMiIiIlERERERAAERHCIiIisREAAAAA",
  "ARGyIiIiJREQAAAAAAAAAAAAABERHSIiIiIiIiIiIiIiIiIiu7URERERERERERERERGV0zMzMzMzM9kRHSIiIiIxEVIiIiIhERwiIiLBEREREQAAEREiIiIi",
  "EREAAAAAEREyIiIiIREQAAAAAAAAAAAAABERGSIiIiIiIiIiIiIiIiIiLF3bWRERERERERERFVszMzMzMzMzO9ERHCIiIiKxETIiIiIxEVIiIiIxEREREAAA",
  "ERsiIiIjEREAAAAAERHCIiIiMREQAAAAAAAAAAAAABEREdIiIiIiIiIiIiIiIiIiIiNdPdtVVZmZVVW70zMzMzMzMzM7XDERUiIiIiIREcIiIiKxETIiIiKx",
  "EREREAABERMiIiIrEREAAAAAERUiIiIisREQAAAAAAAAAAAAAAEREZwiIiIiIiIiIiIiIiIiIiIjWzMzMzMzMzMzMzMzMzMzMztTIrERMiIiIiMRFSIiIiIR",
  "EcIiIiIRERERAAABERwiIiIpERAAAAABERMiIiIikREAAAAAAAAAAAAAAAERERsiIiIiIiIiIiIiIiIiIiIiLLu9MzMzMzMzMzMzMzMz27wiLBERwiIiIisR",
  "EyIiIiMRFSIiIiMREREQAAABEVIiIiLBERAAAAABERwiIiIsEREAAAAAAAAAAAAAAAAREREyIiIiIiIiIiIiIiIiIiIiIiIju7vTMzMzMzMzM9u7MiIiIxEV",
  "IiIiIiERHCIiIikREyIiIisREREAAAARETIiIiKxERAAAAABEVIiIiItEREAAAAAAAAAAAAAAAABERGcIiIiIiIiIiIiIiIiIiIiIiIiIiw7u7u7u7u7vTIi",
  "IiIiJRETIiIiIjERUiIiK1ERHCIiIikRERAAAAAREcIiIiKREQAAAAARETIiIiIpERAAAAAAAAAAAAAAAAABEREZwiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiwREcIiIiIlERMiLLs7ERUiIiIsEREQAAAAARFSIiIiwREQAAAAAREcIiIiLBERAAAAAAAAAAAAAAAAAAERERXCIiIiIiIiIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiMRGyIiIiLBERwtWzM1ERMiIiIrEREAAAAAERHSIiIi0REQAAAAARGSIiIiLRERAAAAAAAAAAAAAAAAAAARERFcIiIiIiIiIiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiUREyIiIiIxEZu9MzMxERwiIiIpERAAAAAAERHCIiIikREAAAAAERHSIiIiJREQAAAAAAAAAAAAAAAAAAABEREZMiIiIi",
  "IiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIsEREiIiIiJREVMzMzOxEVIiIiLBERAAAAAAERkiIiIsEREAAAAAERHCIiIiwREQAAAAAAAAAAAAAAAAAAAAER",
  "ERmyIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiIiItERsiIiIiwRERGdMzORETIiIiLREREAAAABER0iIiItEREQAAAAERkiIiIiMREREAAAAAAAAAAAAA",
  "AAAAAAAREREZMiIiIiItu7u7u7u7u7u7u7u7u7u7u7u7u7u7u7uxERwiIiIiMREREVM9UREcIiIiKREREQAAABERwiIiIlERERAAABER0iIiIisREREQAAAA",
  "AAAAAAAAAAAAAAABERERFdwiIiIsUzMzMzMzMzMzMzMzMzMzMzMzMzMzMzPREZIiIiIiURERERVZERGyIiIiwREREQAAABEZIiIiLBERERAAABERwiIiIiER",
  "EREQAAAAAAAAAAAAAAAAAAAAERERERlTwiIixTMzMzMzMzMzMzMzMzMzMzMzMzMzMzNREdIiIiIiu7uREREREREyIiIiy7UREQAAAREbIiIiI5kRERAAABEZ",
  "IiIiIsu7kREQAAAAAAAAAAAAAAAAAAAAARERERERlb08zFMzMzMzMzMzMzMzMzMzMzMzMzMzMzOREbMzMzMzMzNRERERERGVVVVVVVkREQAAAREZVVVVVVWR",
  "ERAAARERVVVVVVVVEREAAAAAAAAAAAAAAAAAAAAAAAERERERERERGZlVVVVVVVVVVVVVVVVVVVVVVVVVVVkREREREREREREREREREREREREREREREAAAARER",
  "EREREREREQAAAREREREREREREREAAAAAAAAAAAAAAAAAAAAAAAABERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERERER",
  "EAAAAREREREREREREQAAABERERERERERERAAAAAAAAAAAAAAAAAAAAAAAAAAARERERERERERERERERERERERERERERERERERERERERERERERERERGIERERER",
  "ERERERERAAAAABEREREREREREAAAABERERERERERERAAAAAAAAAAAAAAAAAAAAAAAAAAAAARERERERERERERERERERERERERERERERERERERERERERERERqn",
  "ZxERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEREREREREREREREREREREREREREREYiIiBERiq",
  "ERERGEREcREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABER",
  "5ERPER9EERERhERHEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAERHkRE8R9EEREYRERxERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAREeRETx9EERGEREcREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAABER5ERPhkERhERHEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERHkRE+GEYZERxERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREeRET4GEREcREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABER5ERPhERHEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERHkRG9ERxERAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREeRG9EcREQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABER5G9HEREAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERHm9xERAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAREfoREQAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABEREREAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAERERAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAR",
  "EQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAABEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
  "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
].join("");

// src/ui/jim-logo-palette.ts
var MIN_CONTRAST2 = 3;
var ARTWORK_CHROMA_REFERENCE = 0.12;
var HUE_RETENTION = 0.4;
var MIN_CHROMA_SHARE = 0.55;
var ZERO2 = 0;
var ONE2 = 1;
var WHITE = [255, 255, 255];
var BLACK = [0, 0, 0];
var MIN_RAMP_SPAN = 0.18;
function themeLogoInk(theme) {
  const ramp = logoRamp(theme);
  const cache = /* @__PURE__ */ new Map();
  return (artwork) => {
    const key = artwork[0] << 16 | artwork[1] << 8 | artwork[2];
    const hit = cache.get(key);
    if (hit != null) {
      return hit;
    }
    const mapped = recolour(rgbToOklch(artwork), ramp);
    cache.set(key, mapped);
    return mapped;
  };
}
function logoRamp(theme) {
  const lightnesses = JIM_LOGO_PALETTE.map((entry) => rgbToOklch(entry).lightness);
  const darkest = Math.min(...lightnesses);
  const lightest = Math.max(...lightnesses);
  const foreground = theme.mode === JEDIT_THEME_MODE.Dark ? WHITE : BLACK;
  const background = theme.mode === JEDIT_THEME_MODE.Dark ? BLACK : WHITE;
  const ground = theme.surface.workspace.bgRGB ?? background;
  const ink = rgbToOklch(theme.chrome.titleLogo.fgRGB ?? foreground);
  return {
    shadow: separated(rgbToOklch(theme.chrome.titleLogoShadow.fgRGB ?? foreground), ink, ground),
    ink,
    ground,
    darkest,
    span: lightest - darkest
  };
}
function separated(shadow, ink, ground) {
  if (Math.abs(ink.lightness - shadow.lightness) >= MIN_RAMP_SPAN) {
    return shadow;
  }
  const away = ink.lightness >= rgbToOklch(ground).lightness ? ONE2 : -ONE2;
  return { ...shadow, lightness: clamp3(ink.lightness - away * MIN_RAMP_SPAN) };
}
function recolour(artwork, ramp) {
  const rank = ramp.span === ZERO2 ? ZERO2 : (artwork.lightness - ramp.darkest) / ramp.span;
  const colourfulness = Math.min(ONE2, artwork.chroma / ARTWORK_CHROMA_REFERENCE);
  const themeHue = mixHue(ramp.shadow.hue, ramp.ink.hue, rank);
  const chromaShare = MIN_CHROMA_SHARE + (ONE2 - MIN_CHROMA_SHARE) * colourfulness;
  return legibleOn(
    oklchToRgb({
      lightness: lerp(ramp.shadow.lightness, ramp.ink.lightness, rank),
      chroma: lerp(ramp.shadow.chroma, ramp.ink.chroma, rank) * chromaShare,
      hue: mixHue(themeHue, artwork.hue, HUE_RETENTION * colourfulness)
    }),
    [ramp.ground],
    MIN_CONTRAST2
  );
}
function clamp3(value) {
  return Math.min(ONE2, Math.max(ZERO2, value));
}
function lerp(from, to, amount) {
  return from + (to - from) * amount;
}

// src/ui/jim-logo-screen.ts
var MIN_LOGO_ROWS = 4;
var LOGO_COLUMNS_PER_ROW = 2;
var LOGO_HORIZONTAL_MARGIN = 2;
var LOGO_VERTICAL_MARGIN = 2;
var BRAILLE_CELL_ASPECT_RATIO = 0.5;
var BRAILLE_DARKNESS_THRESHOLD = 0.5;
var BRAILLE_BLANK = "\u2800";
var SURFACE_BLANK = " ";
var GLYPH_SURFACE_FIT = "contain";
var GLYPH_SURFACE_COLOR_MODE = "fg";
var GLYPH_SURFACE_RENDERER_KIND = "braille";
var RGBA_CHANNEL_COUNT = 4;
var OPAQUE_ALPHA = 255;
var TRANSPARENT_INDEX = 0;
var FULL_OPACITY = 1;
var BASE64_ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
var BASE64_PAD = "=";
var BITS_PER_BASE64_CHAR = 6;
var BITS_PER_BYTE = 8;
var BYTE_MASK = 255;
var HIGH_NIBBLE_SHIFT = 4;
var LOW_NIBBLE_MASK = 15;
var JIM_LOGO_FRAME = createJimLogoFrame();
function renderJimLogoScreen(width, height, theme) {
  const surface = fillWithWorkspace(width, height, theme);
  const bounds = jimLogoBounds(width, height);
  if (bounds == null) {
    return surface;
  }
  blitInkOnly(surface, glyphsFor(bounds, theme), bounds.x, bounds.y);
  return surface;
}
var GLYPH_CACHE_LIMIT = 8;
var cachedGlyphs = /* @__PURE__ */ new Map();
function logoCacheKey(theme) {
  return JSON.stringify([
    theme.chrome.titleLogo.fgRGB,
    theme.chrome.titleLogoShadow.fgRGB,
    theme.surface.workspace.bgRGB,
    theme.mode
  ]);
}
function glyphsFor(bounds, theme) {
  const key = `${logoCacheKey(theme)}|${bounds.width}x${bounds.height}`;
  const hit = cachedGlyphs.get(key);
  if (hit != null) {
    return hit.surface;
  }
  const surface = rasterToGlyphSurface(JIM_LOGO_FRAME, {
    columns: bounds.width,
    rows: bounds.height,
    fit: GLYPH_SURFACE_FIT,
    cellAspectRatio: BRAILLE_CELL_ASPECT_RATIO,
    colorMode: GLYPH_SURFACE_COLOR_MODE,
    renderer: {
      kind: GLYPH_SURFACE_RENDERER_KIND,
      threshold: BRAILLE_DARKNESS_THRESHOLD
    }
  });
  recolourToTheme(surface, theme);
  if (cachedGlyphs.size >= GLYPH_CACHE_LIMIT) {
    const oldest = cachedGlyphs.keys().next().value;
    if (oldest != null) {
      cachedGlyphs.delete(oldest);
    }
  }
  cachedGlyphs.set(key, { key, surface });
  return surface;
}
function recolourToTheme(glyphs, theme) {
  const ink = themeLogoInk(theme);
  for (let y = 0; y < glyphs.height; y += 1) {
    for (let x = 0; x < glyphs.width; x += 1) {
      const cell = glyphs.get(x, y);
      if (cell.fgRGB == null) {
        continue;
      }
      glyphs.set(x, y, { ...cell, fgRGB: ink(cell.fgRGB) });
    }
  }
}
function fillWithWorkspace(width, height, theme) {
  const token = theme.surface.workspace;
  const surface = createSurface(width, height, { char: SURFACE_BLANK, empty: false });
  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      surface.set(x, y, {
        char: SURFACE_BLANK,
        opacity: FULL_OPACITY,
        fg: token.fg,
        fgRGB: token.fgRGB,
        bg: token.bg,
        bgRGB: token.bgRGB,
        empty: false
      });
    }
  }
  return surface;
}
function jimLogoBounds(width, height) {
  const availableRows = Math.min(
    height - LOGO_VERTICAL_MARGIN * 2,
    Math.floor((width - LOGO_HORIZONTAL_MARGIN * 2) / LOGO_COLUMNS_PER_ROW)
  );
  if (availableRows < MIN_LOGO_ROWS) {
    return void 0;
  }
  const logoWidth = availableRows * LOGO_COLUMNS_PER_ROW;
  return {
    x: Math.floor((width - logoWidth) / 2),
    y: Math.floor((height - availableRows) / 2),
    width: logoWidth,
    height: availableRows
  };
}
function blitInkOnly(target, glyphs, originX, originY) {
  for (let y = 0; y < glyphs.height; y += 1) {
    for (let x = 0; x < glyphs.width; x += 1) {
      const glyph = glyphs.get(x, y);
      if (glyph.char === BRAILLE_BLANK || glyph.char === SURFACE_BLANK) {
        continue;
      }
      const cell = target.get(originX + x, originY + y);
      target.set(originX + x, originY + y, {
        ...cell,
        char: glyph.char,
        fg: glyph.fg,
        fgRGB: glyph.fgRGB,
        empty: false
      });
    }
  }
}
function createJimLogoFrame() {
  const size = JIM_LOGO_FRAME_SIZE;
  const indices = unpackIndices(size * size);
  const data = new Uint8ClampedArray(size * size * RGBA_CHANNEL_COUNT);
  for (let pixel = 0; pixel < indices.length; pixel += 1) {
    const index = indices[pixel] ?? TRANSPARENT_INDEX;
    if (index === TRANSPARENT_INDEX) {
      continue;
    }
    const colour = JIM_LOGO_PALETTE[index - 1];
    if (colour == null) {
      continue;
    }
    const offset = pixel * RGBA_CHANNEL_COUNT;
    data[offset] = colour[0];
    data[offset + 1] = colour[1];
    data[offset + 2] = colour[2];
    data[offset + 3] = OPAQUE_ALPHA;
  }
  return { width: size, height: size, data };
}
function unpackIndices(count) {
  const packed = decodeBase64(JIM_LOGO_PACKED_INDICES);
  const indices = new Uint8Array(count);
  for (let i = 0; i < count; i += 1) {
    const byte = packed[i >> 1] ?? 0;
    indices[i] = (i % 2 === 0 ? byte >> HIGH_NIBBLE_SHIFT : byte) & LOW_NIBBLE_MASK;
  }
  return indices;
}
function decodeBase64(text) {
  const bytes = [];
  let accumulator = 0;
  let bits = 0;
  for (const character of text) {
    if (character === BASE64_PAD) {
      break;
    }
    const value = BASE64_ALPHABET.indexOf(character);
    if (value < 0) {
      continue;
    }
    accumulator = accumulator << BITS_PER_BASE64_CHAR | value;
    bits += BITS_PER_BASE64_CHAR;
    if (bits >= BITS_PER_BYTE) {
      bits -= BITS_PER_BYTE;
      bytes.push(accumulator >> bits & BYTE_MASK);
    }
  }
  return Uint8Array.from(bytes);
}

// src/app/workspace/surface-fill.ts
function fillSurface4(surface, token) {
  surface.fill({
    char: " ",
    fg: token.fg,
    fgRGB: token.fgRGB,
    bg: token.bg,
    bgRGB: token.bgRGB,
    empty: false
  });
}
function applyBackground2(surface, token) {
  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      const cell = surface.get(x, y);
      surface.set(x, y, {
        ...cell,
        char: cell.char.length > 0 ? cell.char : " ",
        fg: token.fg,
        fgRGB: token.fgRGB,
        bg: token.bg,
        bgRGB: token.bgRGB,
        empty: false
      });
    }
  }
}

// src/app/workspace/file-explorer-preview-view.ts
var PREVIEW_PAD = 1;
var PAD_MULTIPLIER = 2;
var PREVIEW_BODY_TOP = 3;
var PREVIEW_LABEL = "fileExplorer.preview_label";
var PREVIEW_LOADING = "fileExplorer.preview_loading";
var PREVIEW_BINARY = "fileExplorer.preview_binary";
var PREVIEW_UNAVAILABLE = "fileExplorer.preview_unavailable";
var PREVIEW_TRUNCATED = "fileExplorer.preview_truncated";
var PREVIEW_UNSAVED_BUFFER = "fileExplorer.preview_unsaved_buffer";
var LINE_SEPARATOR2 = "\n";
function renderFileExplorerPreview(model, width, height) {
  if (!fileExplorerHasFocus(model)) return void 0;
  const entry = selectedFileSearchEntry(model);
  if (entry?.kind !== FileEntryKinds.File) return void 0;
  const surface = createSurface(width, height);
  fillSurface4(surface, model.jeditTheme.surface.workspace);
  const innerWidth = Math.max(0, width - PREVIEW_PAD * PAD_MULTIPLIER);
  const header = `${model.i18n.t(PREVIEW_LABEL)} \xB7 ${entry.name}`;
  const label = stringToSurface(fitBlock(header, innerWidth, 1), innerWidth, 1);
  applyBackground2(label, model.jeditTheme.surface.header);
  surface.blit(label, PREVIEW_PAD, PREVIEW_PAD);
  const result = model.fileExplorerPreview?.entry === entry ? model.fileExplorerPreview.result : void 0;
  const notice = previewNotice(model, result).flatMap((line) => wrapLine(line, innerWidth));
  const lines = [...notice, ...previewSourceLines(result)];
  const bodyHeight = Math.max(0, height - PREVIEW_BODY_TOP - PREVIEW_PAD);
  const body = stringToSurface(fitBlock(lines.join(LINE_SEPARATOR2), innerWidth, bodyHeight), innerWidth, bodyHeight);
  applyBackground2(body, model.jeditTheme.surface.workspace);
  surface.blit(body, PREVIEW_PAD, PREVIEW_BODY_TOP);
  if (result?.kind === FilePreviewKinds.Loaded) {
    const offset = notice.length;
    paintPreviewSyntax(surface, filePreviewSourceLines(result.lines), model.fileExplorerPreview?.highlight, {
      x: PREVIEW_PAD,
      y: PREVIEW_BODY_TOP + offset,
      width: innerWidth,
      height: Math.max(0, bodyHeight - offset),
      theme: model.jeditTheme
    });
  }
  return surface;
}
function previewNotice(model, result) {
  if (result == null) return [model.i18n.t(PREVIEW_LOADING)];
  if (result.kind === FilePreviewKinds.Binary) return [model.i18n.t(PREVIEW_BINARY)];
  if (result.kind === FilePreviewKinds.Unavailable) return [model.i18n.t(PREVIEW_UNAVAILABLE)];
  if (result.kind === FilePreviewKinds.UnsavedBuffer) return [model.i18n.t(PREVIEW_UNSAVED_BUFFER)];
  return result.truncated ? [model.i18n.t(PREVIEW_TRUNCATED)] : [];
}
function previewSourceLines(result) {
  return result?.kind === FilePreviewKinds.Loaded ? filePreviewSourceLines(result.lines) : [];
}

// src/ui/markdown-preview.ts
var FENCE_RE = /^\s*```/;
var HEADING_RE = /^\s*(#{1,6})\s+(.*)$/;
var UNORDERED_LIST_RE = /^\s*[-*]\s+(.*)$/;
var ORDERED_LIST_RE = /^\s*(\d+)[.)]\s+(.*)$/;
var QUOTE_RE = /^\s*>\s?(.*)$/;
var RULE_RE = /^\s*([-*_])(?:\s*\1){2,}\s*$/;
var INLINE_CODE_RE = /`([^`]+)`/g;
var LIST_BULLET = "\u2022 ";
var QUOTE_BULLET = "\u2502 ";
var RULE_TEXT = "\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500\u2500";
var MARKDOWN_TOKEN_BY_TONE = /* @__PURE__ */ new Map([
  ["heading-strong", JEDIT_MARKDOWN_TOKEN.HeadingStrong],
  ["heading", JEDIT_MARKDOWN_TOKEN.Heading],
  ["heading-soft", JEDIT_MARKDOWN_TOKEN.HeadingSoft],
  ["list-marker", JEDIT_MARKDOWN_TOKEN.ListMarker],
  ["quote-marker", JEDIT_MARKDOWN_TOKEN.QuoteMarker],
  ["quote-text", JEDIT_MARKDOWN_TOKEN.QuoteText],
  ["code", JEDIT_MARKDOWN_TOKEN.Code],
  ["inline-code", JEDIT_MARKDOWN_TOKEN.InlineCode],
  ["rule", JEDIT_MARKDOWN_TOKEN.Rule]
]);
function previewMarkdownLines(text) {
  const lines = [];
  let inCodeFence = false;
  for (const rawLine of normalizedMarkdownLines(text)) {
    if (FENCE_RE.test(rawLine)) {
      inCodeFence = !inCodeFence;
      continue;
    }
    lines.push(previewMarkdownLine(rawLine, { inCodeFence }));
  }
  return lines;
}
function normalizedMarkdownLines(text) {
  return text.replace(/\r\n/g, "\n").replace(/\r/g, "\n").split("\n");
}
function previewMarkdownLine(rawLine, options) {
  if (options.inCodeFence) {
    return { kind: "code", segments: [{ text: rawLine, tone: "code" }] };
  }
  const parsed = headingPreviewLine(rawLine) ?? unorderedListPreviewLine(rawLine) ?? orderedListPreviewLine(rawLine) ?? quotePreviewLine(rawLine) ?? rulePreviewLine(rawLine) ?? blankPreviewLine(rawLine);
  return parsed ?? {
    kind: "body",
    segments: inlineCodeSegments(rawLine, "body")
  };
}
function headingPreviewLine(rawLine) {
  const headingMatch = rawLine.match(HEADING_RE);
  if (headingMatch == null) {
    return void 0;
  }
  const headingMarks = headingMatch[1] ?? "#";
  const headingText = headingMatch[2] ?? "";
  return {
    kind: headingKind(headingMarks.length),
    segments: inlineCodeSegments(headingText, headingTone(headingMarks.length))
  };
}
function unorderedListPreviewLine(rawLine) {
  const unorderedListMatch = rawLine.match(UNORDERED_LIST_RE);
  return unorderedListMatch == null ? void 0 : listPreviewLine(LIST_BULLET, unorderedListMatch[1] ?? "");
}
function orderedListPreviewLine(rawLine) {
  const orderedListMatch = rawLine.match(ORDERED_LIST_RE);
  return orderedListMatch == null ? void 0 : listPreviewLine(`${orderedListMatch[1] ?? "1"}. `, orderedListMatch[2] ?? "");
}
function listPreviewLine(marker, text) {
  return {
    kind: "list",
    segments: [
      { text: marker, tone: "list-marker" },
      ...inlineCodeSegments(text, "body")
    ]
  };
}
function quotePreviewLine(rawLine) {
  const quoteMatch = rawLine.match(QUOTE_RE);
  if (quoteMatch == null) {
    return void 0;
  }
  return {
    kind: "quote",
    segments: [
      { text: QUOTE_BULLET, tone: "quote-marker" },
      ...inlineCodeSegments(quoteMatch[1] ?? "", "quote-text")
    ]
  };
}
function rulePreviewLine(rawLine) {
  return RULE_RE.test(rawLine) ? { kind: "rule", segments: [{ text: RULE_TEXT, tone: "rule" }] } : void 0;
}
function blankPreviewLine(rawLine) {
  return rawLine.trim().length === 0 ? { kind: "blank", segments: [] } : void 0;
}
function paintMarkdownPreview(surface, options) {
  const lines = previewMarkdownLines(options.text);
  for (let row = 0; row < options.height; row += 1) {
    const line = lines[options.scrollRow + row];
    if (line == null) {
      continue;
    }
    paintPreviewBackground(surface, {
      line,
      x: options.x,
      y: options.y + row,
      width: options.width,
      theme: options.theme
    });
    paintPreviewSegments(surface, {
      segments: line.segments,
      x: options.x,
      y: options.y + row,
      width: options.width,
      theme: options.theme
    });
  }
}
function paintPreviewBackground(surface, options) {
  if (options.line.kind !== "code") {
    return;
  }
  const token = codeLineToken(options.theme);
  for (let column = 0; column < options.width; column += 1) {
    const cell = surface.get(options.x + column, options.y);
    surface.set(options.x + column, options.y, {
      ...cell,
      char: cell.char.length > 0 ? cell.char : " ",
      bg: token.bg,
      bgRGB: token.bgRGB,
      empty: false
    });
  }
}
function paintPreviewSegments(surface, options) {
  let cursor = options.x;
  const end = options.x + options.width;
  for (const segment of options.segments) {
    if (cursor >= end) {
      return;
    }
    const clipped = clipToWidth(segment.text, end - cursor);
    if (clipped.length === 0) {
      continue;
    }
    const segmentSurface = stringToSurface(clipped, [...clipped].length, 1);
    applyToken3(
      segmentSurface,
      tokenForTone(options.theme, segment.tone),
      { target: surface, x: cursor, y: options.y }
    );
    surface.blit(segmentSurface, cursor, options.y);
    cursor += [...clipped].length;
  }
}
function applyToken3(surface, token, beneath) {
  for (let row = 0; row < surface.height; row += 1) {
    for (let column = 0; column < surface.width; column += 1) {
      const cell = surface.get(column, row);
      if (cell.empty) {
        continue;
      }
      const under = beneath.target.get(beneath.x + column, beneath.y + row);
      surface.set(column, row, {
        ...cell,
        fg: token.fg,
        fgRGB: token.fgRGB,
        bg: token.bg ?? under.bg,
        bgRGB: token.bgRGB ?? under.bgRGB,
        modifiers: token.modifiers == null ? void 0 : [...token.modifiers],
        empty: false
      });
    }
  }
}
function tokenForTone(theme, tone) {
  return markdownToken(theme, MARKDOWN_TOKEN_BY_TONE.get(tone) ?? JEDIT_MARKDOWN_TOKEN.Body);
}
function codeLineToken(theme) {
  return markdownToken(theme, JEDIT_MARKDOWN_TOKEN.Code);
}
function markdownToken(theme, token) {
  return theme.markdown.get(token) ?? theme.surface.workspace;
}
function headingKind(depth) {
  if (depth <= 1) {
    return "heading-strong";
  }
  if (depth === 2) {
    return "heading";
  }
  return "heading-soft";
}
function headingTone(depth) {
  if (depth <= 1) {
    return "heading-strong";
  }
  if (depth === 2) {
    return "heading";
  }
  return "heading-soft";
}
function inlineCodeSegments(text, baseTone) {
  const segments = [];
  let cursor = 0;
  for (const match of text.matchAll(INLINE_CODE_RE)) {
    const fullMatch = match[0];
    const codeText = match[1];
    const matchIndex = match.index ?? -1;
    if (matchIndex < 0 || codeText == null) {
      continue;
    }
    if (matchIndex > cursor) {
      segments.push({ text: text.slice(cursor, matchIndex), tone: baseTone });
    }
    segments.push({ text: codeText, tone: "inline-code" });
    cursor = matchIndex + fullMatch.length;
  }
  if (cursor < text.length) {
    segments.push({ text: text.slice(cursor), tone: baseTone });
  }
  if (segments.length === 0) {
    return [{ text, tone: baseTone }];
  }
  return segments;
}

// src/app/workspace/workspace-causal-evidence-explainers.ts
var COVERAGE_UNAVAILABLE = "UNAVAILABLE";
function workspaceGutterWhyEvidence(model, lineNumber, support) {
  const report = workspaceInlinePanelWhyRangeReport(model);
  if (report == null || model.editor?.cursorRow !== lineNumber || report.witness.basisHeadId !== support.nextHeadId) {
    return void 0;
  }
  const origins = rewriteOrigins(report);
  const evidence = rewriteEvidence(report, origins);
  return origins.length > 0 && markerSupportsEvidence(support, evidence) ? evidence : void 0;
}
function workspaceFooterWhyEvidence(model) {
  const report = workspaceInlinePanelWhyRangeReport(model);
  if (report == null) {
    return void 0;
  }
  const origins = rewriteOrigins(report);
  return {
    headId: report.witness.basisHeadId,
    tickReceiptIds: uniqueIds(origins.map((origin) => origin.textTickReceiptId)),
    causalAnchorIds: causalAnchorIds(report),
    coverage: report.witness.result.kind === RESULT_PRODUCED ? report.witness.result.coverage.kind : COVERAGE_UNAVAILABLE
  };
}
function rewriteOrigins(report) {
  return report.witness.result.kind === RESULT_PRODUCED ? report.witness.result.fragments.map((fragment) => fragment.origin).filter(isRewriteOrigin) : [];
}
function isRewriteOrigin(origin) {
  return origin.kind === JeditWhyRangeOriginKinds.Rewrite;
}
function rewriteEvidence(report, origins) {
  return {
    headId: report.witness.basisHeadId,
    rewriteIds: uniqueIds(origins.map((origin) => origin.rewriteId)),
    diffIds: uniqueIds(origins.map((origin) => origin.diffId)),
    tickReceiptIds: uniqueIds(origins.map((origin) => origin.textTickReceiptId))
  };
}
function markerSupportsEvidence(support, evidence) {
  return allIdsSupported(evidence.rewriteIds, support.rewriteIds) && allIdsSupported(evidence.diffIds, support.diffIds) && allIdsSupported(evidence.tickReceiptIds, support.tickReceiptIds);
}
function allIdsSupported(ids, support) {
  const supported = new Set(support);
  return ids.length > 0 && ids.every((id2) => supported.has(id2));
}
function causalAnchorIds(report) {
  return report.witness.result.kind === RESULT_PRODUCED ? uniqueIds(report.witness.result.relatedCheckpoints.flatMap((checkpoint) => checkpoint.anchorAssociation == null ? [] : [checkpoint.anchorAssociation.causalAnchorId])) : [];
}
function uniqueIds(ids) {
  return [...new Set(ids)];
}

// src/app/workspace/workspace-source-projection.ts
var INSERTED_CAUSAL_LINE_MARKER = "INSERTED";
var SOURCE_GUTTER_EXECUTION_POSTURE = Object.freeze({
  Applied: "applied",
  Pending: "pending",
  Obstructed: "obstructed"
});
var PENDING_INTENT_STATUSES = /* @__PURE__ */ new Set([
  WorkspaceTextIntentStatuses.Predicted,
  WorkspaceTextIntentStatuses.Submitted,
  WorkspaceTextIntentStatuses.Rebased
]);
var OBSTRUCTED_INTENT_STATUSES = /* @__PURE__ */ new Set([
  WorkspaceTextIntentStatuses.Blocked,
  WorkspaceTextIntentStatuses.Obstructed,
  WorkspaceTextIntentStatuses.Superseded,
  WorkspaceTextIntentStatuses.Abandoned
]);
function displayEditorForWorkspaceModel(model) {
  const authority = model.textAuthority;
  return isWorkspaceTextAuthorityOpened(authority) && !hasVisibleOptimisticText(authority) && canReadingReplaceWholeEditor(authority.cache) ? editorFromFullWorkspaceTextCache({ ...authority, cache: authority.cache }, model.editor) : model.editor;
}
function sourceWindowForWorkspaceModel(model) {
  if (!isWorkspaceTextAuthorityOpened(model.textAuthority)) {
    return void 0;
  }
  if (hasVisibleOptimisticText(model.textAuthority)) {
    return void 0;
  }
  const projected = projectedSourceWindow(model.textAuthority);
  return projected ?? {
    startLine: model.editor?.scrollRow ?? 0,
    lineCount: 0,
    totalLineCount: model.textAuthority.cache?.totalLineCount ?? 0,
    hasMoreBefore: false,
    hasMoreAfter: false,
    lines: []
  };
}
function sourceHighlightForWorkspaceProjection(model, editorPath) {
  const highlight = model.sourceHighlight;
  if (highlight?.path !== editorPath || !isWorkspaceTextAuthorityOpened(model.textAuthority)) {
    return highlight?.path === editorPath ? highlight : void 0;
  }
  const projection = model.textAuthority.cache?.projection;
  return projection != null && sameProjectionBasis(highlight.projection, projection) ? highlight : void 0;
}
function sourceGutterExecutionReadings(model) {
  const transient = transientGutterExecutionReading(model);
  if (transient != null) {
    return [transient];
  }
  const lineChanges = causalLineChangesForProjection(model);
  if (lineChanges == null) {
    return [];
  }
  const retainedTickReceiptIds = new Set(lineChanges.tickReceiptIds);
  return lineChanges.markers.filter((marker) => hasRetainedTickReceiptSupport(marker.tickReceiptIds, retainedTickReceiptIds)).map((marker) => appliedGutterExecutionReading(model, lineChanges, marker));
}
function sourceGutterLineMarkers(model) {
  return sourceGutterExecutionReadings(model).map((reading) => ({
    lineNumber: reading.lineNumber,
    kind: reading.markerKind
  }));
}
function causalSourceGutterDeletionMarkers(model) {
  const lineChanges = causalLineChangesForProjection(model);
  const retainedTickReceiptIds = new Set(lineChanges?.tickReceiptIds);
  return lineChanges?.deletions.filter((deletion) => hasRetainedTickReceiptSupport(deletion.tickReceiptIds, retainedTickReceiptIds)).map((deletion) => ({
    boundaryLineNumber: deletion.boundaryLineNumber,
    deletedLineCount: deletion.deletedLineCount
  }));
}
function causalLineChangesForProjection(model) {
  if (!isWorkspaceTextAuthorityOpened(model.textAuthority) || hasVisibleOptimisticText(model.textAuthority)) {
    return void 0;
  }
  const lineChanges = model.textAuthority.durability.lineChanges;
  const projection = model.textAuthority.cache?.projection;
  const selectedBasisHeadId = workspaceCausalGutterBasisHeadId(
    model.causalGutterBasis,
    model.textAuthority.durability
  );
  return lineChanges.kind === WorkspaceBufferCausalLineChangeKinds.Available && projection?.basisHeadId === lineChanges.nextHeadId && selectedBasisHeadId === lineChanges.basisHeadId ? lineChanges : void 0;
}
function appliedGutterExecutionReading(model, lineChanges, marker) {
  const tickReceiptIds = [...marker.tickReceiptIds];
  const receiptId = latestAppliedReceiptId(model, tickReceiptIds);
  const whyEvidence = workspaceGutterWhyEvidence(model, marker.lineNumber, {
    nextHeadId: lineChanges.nextHeadId,
    tickReceiptIds: marker.tickReceiptIds,
    rewriteIds: marker.rewriteIds,
    diffIds: marker.diffIds
  });
  return {
    lineNumber: marker.lineNumber,
    markerKind: marker.kind === INSERTED_CAUSAL_LINE_MARKER ? "inserted" : "modified",
    posture: SOURCE_GUTTER_EXECUTION_POSTURE.Applied,
    basisHeadId: lineChanges.basisHeadId,
    nextHeadId: lineChanges.nextHeadId,
    tickReceiptIds,
    rewriteIds: [...marker.rewriteIds],
    diffIds: [...marker.diffIds],
    ...receiptId == null ? {} : { receiptId },
    ...whyEvidence == null ? {} : { whyEvidence }
  };
}
function latestAppliedReceiptId(model, tickReceiptIds) {
  if (!isWorkspaceTextAuthorityOpened(model.textAuthority)) {
    return void 0;
  }
  const causal = model.textAuthority.durability.causal;
  return causal.kind === WorkspaceBufferCausalDurabilityKinds.Admitted && causal.receiptId != null && causal.admittedTickId != null && tickReceiptIds.includes(causal.admittedTickId) ? causal.receiptId : void 0;
}
function transientGutterExecutionReading(model) {
  if (!isWorkspaceTextAuthorityOpened(model.textAuthority)) {
    return void 0;
  }
  const markerKind = transientMarkerKind(model.textAuthority.pendingIntentStatus);
  const event = model.textAuthority.pendingCommandEvent?.event;
  const lineNumber = event?.result.cursorRow;
  if (markerKind == null || lineNumber == null || !Number.isSafeInteger(lineNumber) || lineNumber < 0) {
    return void 0;
  }
  return {
    lineNumber,
    markerKind,
    posture: markerKind,
    tickReceiptIds: [],
    rewriteIds: [],
    diffIds: [],
    ...transientGutterExecutionMetadata(model)
  };
}
function transientGutterExecutionMetadata(model) {
  if (!isWorkspaceTextAuthorityOpened(model.textAuthority)) {
    return {};
  }
  const authority = model.textAuthority;
  const event = authority.pendingCommandEvent?.event;
  return {
    ...authority.pendingClientSeq == null ? {} : { clientSeq: authority.pendingClientSeq },
    ...authority.blockedByClientSeq == null ? {} : { blockerClientSeq: authority.blockedByClientSeq },
    ...event == null ? {} : { eventId: event.eventId },
    ...event?.target == null ? {} : { target: event.target },
    ...authority.lastObstruction == null ? {} : { obstructionMessage: authority.lastObstruction.message }
  };
}
function transientMarkerKind(status) {
  if (status != null && PENDING_INTENT_STATUSES.has(status)) {
    return SOURCE_GUTTER_EXECUTION_POSTURE.Pending;
  }
  return status != null && OBSTRUCTED_INTENT_STATUSES.has(status) ? SOURCE_GUTTER_EXECUTION_POSTURE.Obstructed : void 0;
}
function hasRetainedTickReceiptSupport(markerTickReceiptIds, retainedTickReceiptIds) {
  return markerTickReceiptIds.length > 0 && markerTickReceiptIds.every((tickReceiptId) => retainedTickReceiptIds.has(tickReceiptId));
}
function sameProjectionBasis(left, right) {
  return left?.basisHeadId === right?.basisHeadId && left?.byteRange.startByte === right?.byteRange.startByte && left?.byteRange.endByte === right?.byteRange.endByte;
}

// src/app/workspace/viewer-content.ts
var MIN_VIEWPORT_DIMENSION = 1;
var VIEWER_PAD_MULTIPLIER = 2;
function createViewerContentRenderer() {
  return { renderViewer };
}
function renderViewer(model, width, height) {
  const explorerPreview = renderFileExplorerPreview(model, width, height);
  if (explorerPreview != null) return explorerPreview;
  const editor = displayEditorForWorkspaceModel(model);
  if (editor == null) {
    return renderJimLogoScreen(width, height, model.jeditTheme);
  }
  const surface = createSurface(width, height);
  fillSurface4(surface, model.jeditTheme.surface.workspace);
  if (model.viewMode === ViewModes.Preview && isWorkspaceMarkdownFile(editor.path)) {
    return renderPreview(surface, editor, model.jeditTheme, width, height);
  }
  const viewport2 = viewerViewport2(width, height);
  return renderSourceViewer(
    surface,
    editor,
    sourceHighlightForWorkspaceProjection(model, editor.path),
    {
      viewport: viewport2,
      leftPad: VIEWER_LEFT_PAD,
      topPad: VIEWER_TOP_PAD,
      theme: model.jeditTheme,
      lineNumberMode: model.lineNumberMode,
      gutterDimmed: model.gutterDimmed,
      lineMarkers: sourceGutterLineMarkers(model),
      deletionMarkers: causalSourceGutterDeletionMarkers(model),
      reading: sourceWindowForWorkspaceModel(model)
    }
  );
}
function isWorkspaceMarkdownPreviewAvailable(model) {
  const editor = displayEditorForWorkspaceModel(model);
  return editor != null && isWorkspaceMarkdownFile(editor.path);
}
function renderPreview(surface, editor, theme, width, height) {
  const viewport2 = viewerViewport2(width, height);
  paintMarkdownPreview(surface, {
    text: editor?.lines.join("\n") ?? "",
    scrollRow: editor?.scrollRow ?? 0,
    x: VIEWER_LEFT_PAD,
    y: VIEWER_TOP_PAD,
    width: viewport2.width,
    height: viewport2.height,
    theme
  });
  return surface;
}
function viewerViewport2(width, height) {
  return {
    width: Math.max(MIN_VIEWPORT_DIMENSION, width - VIEWER_LEFT_PAD * VIEWER_PAD_MULTIPLIER),
    height: Math.max(MIN_VIEWPORT_DIMENSION, height - VIEWER_TOP_PAD * VIEWER_PAD_MULTIPLIER)
  };
}

// src/ui/graft-drawer.ts
var GRAFT_CHANGE_ROWS2 = 5;
var GRAFT_RECEIPT_PAYLOAD_ROWS2 = 3;
var GRAFT_RECEIPT_VALUE_ITEMS = 3;
var GRAFT_RECEIPT_VALUE_DEPTH = 2;
var GRAFT_RECEIPT_VALUE_TEXT = 120;
var COLORFUL_ACTIVE_SUMMARY = "Colorful prose projection is active.";
function renderGraftDrawerLines(model, width, height) {
  const info = model.graftInfo;
  if (model.editor == null) {
    return fitGraftDrawerLines(["graft", "", "open a file to inspect it"], width);
  }
  if (info == null) {
    return fitGraftDrawerLines([
      "graft",
      "",
      model.graftLoading ? "loading..." : "no graft data loaded"
    ], width);
  }
  return renderLoadedGraftDrawerLines(model, info, width, height);
}
function renderLoadedGraftDrawerLines(model, info, width, height) {
  const metaLines = [
    "graft",
    info.relativePath,
    `source: ${projectionSourceForInfo(info)}`,
    `posture: ${projectionPostureForInfo(info)}`,
    model.graftLoading ? "loading..." : info.notice ?? "",
    info.error == null ? "" : `error: ${info.error}`,
    ...projectionLaneLines(info, model.expandedProjectionLaneIndex),
    ...obstructionReceiptLines(info),
    "outline"
  ];
  const changeLines = ["", "changes", ...info.changeLines];
  const outlineHeight = Math.max(1, height - metaLines.length - Math.min(GRAFT_CHANGE_ROWS2, changeLines.length));
  const outlineStart = graftOutlineScroll(model.graftSelectedIndex, info.outlineItems.length, outlineHeight);
  const outlineLines = info.outlineItems.length === 0 ? emptyOutlineLines(model, info) : info.outlineItems.slice(outlineStart, outlineStart + outlineHeight).map((item, index) => formatGraftOutlineLine(item, {
    selected: outlineStart + index === model.graftSelectedIndex
  }));
  return [
    ...metaLines.map((line) => fitLine(line, width)),
    ...outlineLines.map((line) => fitLine(line, width)),
    ...changeLines.slice(0, Math.max(0, height - metaLines.length - outlineLines.length)).map((line) => fitLine(line, width))
  ];
}
function fitGraftDrawerLines(lines, width) {
  return lines.map((line) => fitLine(line, width));
}
function projectionSourceForInfo(info) {
  return info.projectionSource ?? GraftProjectionSources.SavedFile;
}
function projectionPostureForInfo(info) {
  if (info.projectionPosture != null) {
    return info.projectionPosture;
  }
  return info.error == null ? GraftProjectionPostures.Current : GraftProjectionPostures.Obstructed;
}
function projectionLaneLines(info, expandedProjectionLaneIndex) {
  return graftProjectionPanelLanes(info).flatMap((lane, index) => renderProjectionLane(lane, index, expandedProjectionLaneIndex));
}
function renderProjectionLane(lane, index, expandedProjectionLaneIndex) {
  return [
    lane.title,
    `state: ${formatReceiptScalar(lane.state)}`,
    ...lane.digest == null ? [] : [`${lane.digest.label}: ${formatReceiptScalar(lane.digest.value)}`],
    ...lane.metadata.map((entry) => `${entry.label}: ${formatReceiptScalar(entry.value)}`),
    ...lane.summaryLines.map(formatReceiptScalar),
    ...expandedProjectionPayloadLines(lane, index, expandedProjectionLaneIndex)
  ];
}
function expandedProjectionPayloadLines(lane, index, expandedProjectionLaneIndex) {
  return expandedProjectionLaneIndex === index && lane.reviewPayload != null ? projectionReviewPayloadLines(lane.reviewPayload) : [];
}
function obstructionReceiptLines(info) {
  const receipt = info.obstructionReceipt;
  if (receipt == null) {
    return [];
  }
  return [
    "receipt",
    `outcome: ${formatReceiptScalar(receipt.outcomeKind)}`,
    `target: ${targetIrReceiptLabel(receipt)}`,
    ...receipt.reasonKind == null ? [] : [`reason: ${formatReceiptScalar(receipt.reasonKind)}`],
    ...receipt.reasonPayload == null ? [] : reasonPayloadLines(receipt.reasonPayload)
  ];
}
function targetIrReceiptLabel(receipt) {
  const digest = formatReceiptScalar(receipt.targetIrDigest);
  return receipt.targetIrDomain == null ? digest : `${formatReceiptScalar(receipt.targetIrDomain)} ${digest}`;
}
function formatReceiptScalar(value) {
  return limitReceiptText(JSON.stringify(value).slice(1, -1));
}
function formatJsonObject(value, childDepth) {
  const keys = sortedJsonObjectKeys(value);
  if (keys.length === 0) {
    return "{}";
  }
  const visibleKeys = keys.slice(0, GRAFT_RECEIPT_VALUE_ITEMS);
  const omittedEntries = keys.length - visibleKeys.length;
  const entries = formatJsonObjectEntries(value, visibleKeys, childDepth);
  return omittedEntries === 0 ? entries.join(", ") : `${entries.join(", ")}, ... ${String(omittedEntries)} more`;
}
function reasonPayloadLines(value) {
  const keys = sortedJsonObjectKeys(value);
  if (keys.length === 0) {
    return ["payload: {}"];
  }
  const visibleKeys = keys.slice(0, GRAFT_RECEIPT_PAYLOAD_ROWS2);
  const omittedEntries = keys.length - visibleKeys.length;
  const visibleEntries = formatJsonObjectEntries(value, visibleKeys, 0);
  const visibleLines = visibleEntries.map((entry) => `payload: ${entry}`);
  return omittedEntries === 0 ? visibleLines : [
    ...visibleLines,
    `payload: ... ${String(omittedEntries)} more`
  ];
}
function sortedJsonObjectKeys(value) {
  return Object.keys(value).sort();
}
function formatJsonObjectEntries(value, keys, childDepth) {
  return keys.map((key) => `${formatJsonKey2(key)}=${formatJsonValue(value[key], childDepth)}`);
}
function formatJsonKey2(value) {
  return limitReceiptText(JSON.stringify(value));
}
function formatJsonValue(value, depth) {
  if (value === void 0 || value === null) {
    return "null";
  }
  if (isJsonArray2(value)) {
    return formatJsonArray(value, depth);
  }
  if (isJsonObject2(value)) {
    return formatNestedJsonObject(value, depth);
  }
  if (typeof value === "string") {
    return limitReceiptText(JSON.stringify(value));
  }
  return limitReceiptText(String(value));
}
function formatJsonArray(value, depth) {
  if (depth >= GRAFT_RECEIPT_VALUE_DEPTH) {
    return "[...]";
  }
  const visibleItems = value.slice(0, GRAFT_RECEIPT_VALUE_ITEMS);
  const omittedItems = value.length - visibleItems.length;
  const entries = visibleItems.map((item) => formatJsonValue(item, depth + 1));
  const text = omittedItems === 0 ? `[${entries.join(", ")}]` : `[${entries.join(", ")}, ... ${String(omittedItems)} more]`;
  return limitReceiptText(text);
}
function formatNestedJsonObject(value, depth) {
  if (depth >= GRAFT_RECEIPT_VALUE_DEPTH) {
    return "{...}";
  }
  const objectText = formatJsonObject(value, depth + 1);
  return objectText === "{}" ? objectText : limitReceiptText(`{${objectText}}`);
}
function limitReceiptText(value) {
  return value.length <= GRAFT_RECEIPT_VALUE_TEXT ? value : `${value.slice(0, GRAFT_RECEIPT_VALUE_TEXT)}...`;
}
function isJsonArray2(value) {
  return Array.isArray(value);
}
function isJsonObject2(value) {
  return typeof value === "object" && !Array.isArray(value);
}
function emptyOutlineLines(model, info) {
  if (colorfulProseProjectionAvailable(model, info)) {
    return [
      "prose projection active",
      "structural outline unavailable for this file type"
    ];
  }
  return ["structural outline unavailable"];
}
function colorfulProseProjectionAvailable(model, info) {
  if (!isPlainTextPath(info.relativePath)) {
    return false;
  }
  if (projectionSourceForInfo(info) === GraftProjectionSources.ColorfulProse) {
    return true;
  }
  if (model.graftDiagnostics?.summary === COLORFUL_ACTIVE_SUMMARY) {
    return true;
  }
  const sourceHighlight = model.sourceHighlight;
  return sourceHighlight != null && sourceHighlight.path === info.path && sourceHighlight.error == null;
}
function isPlainTextPath(filePath) {
  return filePath.toLowerCase().endsWith(".txt");
}

// src/ui/file-search-results.ts
var CHARACTER_STEP2 = 1;
function highlightFileSearchMatches(surface, entries, theme, selection) {
  entries.forEach(({ entry, matchIndexes, index: sourceIndex, depth }, row) => {
    const selected = sourceIndex === selection.selectedIndex;
    paintFileSearchRow(surface, row, theme, { selected, hovered: sourceIndex === selection.hoveredIndex });
    const characters = Array.from(entry.name);
    for (const index of matchIndexes) {
      const column = fileTreeNameColumn(entry, depth) + visibleLineLength(characters.slice(0, index).join(""));
      const width = visibleLineLength(characters[index] ?? "");
      for (let x = column; x < Math.min(surface.width, column + width); x += CHARACTER_STEP2) {
        const cell = surface.get(x, row);
        surface.set(x, row, {
          ...cell,
          fg: selected ? cell.fg : theme.chrome.activeEdge.fg,
          fgRGB: selected ? cell.fgRGB : theme.chrome.activeEdge.fgRGB,
          modifiers: [...cell.modifiers ?? [], JEDIT_TEXT_MODIFIER.Bold]
        });
      }
    }
  });
}
function paintFileSearchRow(surface, row, theme, state) {
  if (!state.selected && !state.hovered) return;
  const token = state.selected ? filledSelectionToken(theme) : theme.surface.currentLine;
  for (let x = 0; x < surface.width; x += CHARACTER_STEP2) {
    const cell = surface.get(x, row);
    surface.set(x, row, { ...cell, fg: token.fg, fgRGB: token.fgRGB, bg: token.bg, bgRGB: token.bgRGB });
  }
}

// src/app/workspace/file-explorer-view.ts
var PAD_MULTIPLIER2 = 2;
var MIN_WIDTH = 1;
var SEARCH_EMPTY_KEY = "fileExplorer.empty";
var HEADER_COPY = FOOTER_COPY;
var HEADER_GAP = "  ";
var QUERY_SEPARATOR = ": ";
function renderFileExplorer(model, width, height) {
  const surface = createSurface(width, height);
  fillSurface4(surface, model.jeditTheme.surface.drawer);
  const innerWidth = Math.max(MIN_WIDTH, width - DRAWER_INNER_PAD * PAD_MULTIPLIER2);
  const query = fileSearchState(model).input;
  const header = query.length === 0 ? `${model.i18n.t(HEADER_COPY.Files)}${HEADER_GAP}${model.i18n.t(HEADER_COPY.FilterHint)}` : `${model.i18n.t(HEADER_COPY.Filter)}${QUERY_SEPARATOR}${query}`;
  const title = stringToSurface(fitBlock(header, innerWidth, 1), innerWidth, 1);
  applyBackground2(title, model.jeditTheme.surface.drawer);
  surface.blit(title, DRAWER_INNER_PAD, FILE_SEARCH_ROW);
  paintFileSearchResults(surface, model, innerWidth, fileSearchListHeight(height));
  return surface;
}
function paintFileSearchResults(surface, model, width, height) {
  if (height <= 0) return;
  const entries = fileSearchEntries(model);
  const selected = entries.findIndex(({ index }) => index === model.selectedIndex);
  const offset = listScrollOffset(selected, entries.length, height);
  const lines = entries.length === 0 ? [model.i18n.t(SEARCH_EMPTY_KEY)] : entries.slice(offset, offset + height).map(({ entry, index, depth, expanded }) => formatTreeLine(entry, {
    selected: index === model.selectedIndex,
    depth,
    expanded
  }));
  const content = stringToSurface(fitBlock(lines.join("\n"), width, height), width, height);
  applyBackground2(content, model.jeditTheme.surface.drawer);
  highlightFileSearchMatches(content, entries.slice(offset, offset + height), model.jeditTheme, {
    selectedIndex: model.selectedIndex,
    hoveredIndex: model.fileHoveredIndex
  });
  surface.blit(content, DRAWER_INNER_PAD, FILE_SEARCH_LIST_TOP);
}

// src/app/workspace/viewer-drawers.ts
var MIN_VIEWPORT_DIMENSION2 = 1;
var DRAWER_PAD_MULTIPLIER = 2;
function renderDrawer(kind, model, width, height) {
  if (kind === DrawerKinds.Graft) {
    return renderGraftDrawer(model, width, height);
  }
  return renderFileExplorer(model, width, height);
}
function renderGraftDrawer(model, width, height) {
  const surface = createSurface(width, height);
  fillSurface4(surface, model.jeditTheme.surface.drawer);
  const innerWidth = Math.max(MIN_VIEWPORT_DIMENSION2, width - DRAWER_INNER_PAD * DRAWER_PAD_MULTIPLIER);
  const innerHeight = Math.max(MIN_VIEWPORT_DIMENSION2, height - DRAWER_INNER_PAD * DRAWER_PAD_MULTIPLIER);
  const lines = renderGraftDrawerLines(model, innerWidth, innerHeight);
  const content = stringToSurface(fitBlock(lines.join("\n"), innerWidth, innerHeight), innerWidth, innerHeight);
  applyBackground2(content, model.jeditTheme.surface.drawer);
  surface.blit(content, DRAWER_INNER_PAD, DRAWER_INNER_PAD);
  return surface;
}

// src/app/workspace/small-terminal-view.ts
function renderSmallTerminalNotice(columns, rows) {
  const message2 = [
    "",
    "jedit",
    "",
    `need at least ${MIN_COLUMNS} columns x ${MIN_ROWS} rows`,
    `current terminal: ${columns} x ${rows}`
  ].join("\n");
  return stringToSurface(fitBlock(message2, columns, rows), columns, rows);
}

// src/ports/graft-diagnostics.ts
var GRAFT_DIAGNOSTIC_STATUS = Object.freeze({
  Ok: "ok",
  Warning: "warn",
  Error: "error"
});

// src/ui/graft-diagnostics-panel.ts
var DIAGNOSTICS_PANEL_MIN_WIDTH = 36;
var DIAGNOSTICS_PANEL_MAX_WIDTH = 58;
var DIAGNOSTICS_PANEL_WIDTH_RATIO = 0.4;
var DIAGNOSTICS_HEADER_ROW = 1;
var DIAGNOSTICS_HINT_ROW = 2;
var DIAGNOSTICS_SUMMARY_ROW = 4;
var DIAGNOSTICS_SUMMARY_ROWS = 2;
var DIAGNOSTICS_FIRST_ROW = 7;
var DIAGNOSTICS_LEFT_PAD = 2;
var DIAGNOSTICS_DETAIL_INDENT = 2;
var DIAGNOSTICS_DETAIL_ROWS = 2;
var DIAGNOSTICS_ROW_HEIGHT = 3;
var DIAGNOSTICS_LABEL_SEPARATOR = ": ";
var DIAGNOSTICS_LOADING_TEXT = "loading";
var DIAGNOSTICS_FALLBACK_TITLE = "Graft diagnostics";
var DIAGNOSTICS_FALLBACK_SUMMARY = "Open diagnostics to inspect Graft and Colorful.";
var DIAGNOSTICS_CLOSE_HINT = "F2 close \xB7 Esc back \xB7 Enter refresh";
var DIAGNOSTICS_STATUS_LABEL_OK = "ok";
var DIAGNOSTICS_STATUS_LABEL_WARNING = "warn";
var DIAGNOSTICS_STATUS_LABEL_ERROR = "error";
function resolveGraftDiagnosticsPanelWidth(columns) {
  const boundedColumns = Math.max(DIAGNOSTICS_PANEL_MIN_WIDTH, columns);
  return Math.min(
    Math.max(DIAGNOSTICS_PANEL_MIN_WIDTH, Math.floor(boundedColumns * DIAGNOSTICS_PANEL_WIDTH_RATIO)),
    Math.max(DIAGNOSTICS_PANEL_MIN_WIDTH, boundedColumns - DIAGNOSTICS_LEFT_PAD),
    DIAGNOSTICS_PANEL_MAX_WIDTH
  );
}
function renderGraftDiagnosticsPanel(options) {
  const surface = createSurface(options.width, options.height);
  fillSurface5(surface, options.theme.surface.drawer);
  paintText3(surface, panelTitle(options), DIAGNOSTICS_LEFT_PAD, DIAGNOSTICS_HEADER_ROW, titleToken(options));
  paintText3(surface, DIAGNOSTICS_CLOSE_HINT, DIAGNOSTICS_LEFT_PAD, DIAGNOSTICS_HINT_ROW, hintToken(options));
  paintProse(surface, {
    text: panelSummary(options),
    x: DIAGNOSTICS_LEFT_PAD,
    y: DIAGNOSTICS_SUMMARY_ROW,
    maxRows: DIAGNOSTICS_SUMMARY_ROWS,
    token: summaryToken(options)
  });
  paintRows(surface, options);
  return surface;
}
function panelTitle(options) {
  return options.report?.title ?? DIAGNOSTICS_FALLBACK_TITLE;
}
function panelSummary(options) {
  if (options.loading) {
    return `${DIAGNOSTICS_LOADING_TEXT} ${options.report?.summary ?? DIAGNOSTICS_FALLBACK_SUMMARY}`;
  }
  return options.report?.summary ?? DIAGNOSTICS_FALLBACK_SUMMARY;
}
function paintRows(surface, options) {
  const rows = options.report?.rows ?? [];
  rows.forEach((row, index) => paintRow(surface, row, DIAGNOSTICS_FIRST_ROW + index * DIAGNOSTICS_ROW_HEIGHT, options));
}
function paintRow(surface, row, y, options) {
  paintText3(surface, rowLine(row), DIAGNOSTICS_LEFT_PAD, y, rowToken(options, row.status));
  if (row.detail != null) {
    paintProse(surface, {
      text: row.detail,
      x: DIAGNOSTICS_LEFT_PAD + DIAGNOSTICS_DETAIL_INDENT,
      y: y + 1,
      maxRows: DIAGNOSTICS_DETAIL_ROWS,
      token: hintToken(options)
    });
  }
}
function rowLine(row) {
  return `${statusLabel(row.status)} ${row.label}${DIAGNOSTICS_LABEL_SEPARATOR}${row.value}`;
}
function statusLabel(status) {
  if (status === GRAFT_DIAGNOSTIC_STATUS.Ok) {
    return DIAGNOSTICS_STATUS_LABEL_OK;
  }
  if (status === GRAFT_DIAGNOSTIC_STATUS.Warning) {
    return DIAGNOSTICS_STATUS_LABEL_WARNING;
  }
  return DIAGNOSTICS_STATUS_LABEL_ERROR;
}
function titleToken(options) {
  return options.theme.markdown.get(JEDIT_MARKDOWN_TOKEN.Heading) ?? drawerToken(options);
}
function summaryToken(options) {
  return options.theme.markdown.get(JEDIT_MARKDOWN_TOKEN.HeadingSoft) ?? drawerToken(options);
}
function hintToken(options) {
  return options.theme.source.get(JEDIT_SOURCE_TOKEN.Comment) ?? drawerToken(options);
}
function rowToken(options, status) {
  if (status === GRAFT_DIAGNOSTIC_STATUS.Error) {
    return options.theme.cursor.normal;
  }
  return drawerToken(options);
}
function drawerToken(options) {
  return options.theme.surface.drawer;
}
function paintText3(surface, text, x, y, token) {
  if (y < 0 || y >= surface.height || x >= surface.width) {
    return;
  }
  const width = Math.max(1, surface.width - x);
  const line = stringToSurface(fitLine(text, width), width, 1);
  applyToken4(line, token);
  surface.blit(line, x, y);
}
function paintProse(surface, options) {
  if (options.y < 0 || options.y >= surface.height || options.x >= surface.width) {
    return;
  }
  const prose = proseSurface(
    options.text,
    { width: Math.max(1, surface.width - options.x) }
  );
  applyToken4(prose, options.token);
  surface.blit(
    prose,
    options.x,
    options.y,
    0,
    0,
    prose.width,
    Math.min(options.maxRows, prose.height)
  );
}
function fillSurface5(surface, token) {
  surface.fill({
    char: " ",
    fg: token.fg,
    fgRGB: token.fgRGB,
    bg: token.bg,
    bgRGB: token.bgRGB,
    empty: false
  });
}
function applyToken4(surface, token) {
  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      const cell = surface.get(x, y);
      surface.set(x, y, {
        ...cell,
        fg: token.fg,
        fgRGB: token.fgRGB,
        bg: token.bg,
        bgRGB: token.bgRGB,
        modifiers: token.modifiers == null ? void 0 : [...token.modifiers],
        empty: false
      });
    }
  }
}

// src/ui/startup-file-modal.ts
var STARTUP_MODAL_FALLBACK_FOREGROUND = "#e2e7ec";
var STARTUP_MODAL_FALLBACK_BACKGROUND = "#0e1116";
var STARTUP_MODAL_MAX_WIDTH = 72;
var STARTUP_MODAL_MIN_WIDTH = 36;
var STARTUP_MODAL_WIDTH_RATIO = 0.62;
var STARTUP_MODAL_BODY_MIN_WIDTH = 1;
var STARTUP_MODAL_BODY_HORIZONTAL_BORDER = 4;
var STARTUP_MODAL_CWD_ROW = 0;
var STARTUP_MODAL_LIST_LABEL_ROW = 2;
var STARTUP_MODAL_FIRST_FILE_ROW = 3;
var STARTUP_MODAL_SCROLLBAR_TRACK_CHAR = "\u2502";
var STARTUP_MODAL_SCROLLBAR_THUMB_CHAR = "\u2588";
function renderStartupFileDrawer(options) {
  const width = resolveStartupFileDrawerWidth(
    options.screenWidth,
    options.progress
  );
  if (width <= 0 || options.screenHeight <= 0) {
    return createSurface(width, Math.max(0, options.screenHeight));
  }
  const body = createStartupFileModalBody({
    ...options,
    width: Math.max(
      STARTUP_MODAL_BODY_MIN_WIDTH,
      width - STARTUP_MODAL_BODY_HORIZONTAL_BORDER
    ),
    height: Math.max(0, options.screenHeight - 2)
  });
  const overlay = drawer({
    anchor: "left",
    title: options.copy.title,
    content: body,
    screenWidth: options.screenWidth,
    screenHeight: options.screenHeight,
    width,
    borderToken: tokenValue2(options.theme.chrome.activeEdge),
    bgToken: tokenValue2(options.theme.surface.drawer)
  });
  return overlay.surface ?? createSurface(width, options.screenHeight);
}
function resolveStartupFileDrawerWidth(screenWidth, progress) {
  return Math.round(
    resolveStartupFileDrawerMaxWidth(screenWidth) * clamp013(progress)
  );
}
function resolveStartupFileDrawerMaxWidth(screenWidth) {
  const ratioWidth = Math.floor(screenWidth * STARTUP_MODAL_WIDTH_RATIO);
  return Math.min(
    STARTUP_MODAL_MAX_WIDTH,
    Math.max(STARTUP_MODAL_MIN_WIDTH, ratioWidth)
  );
}
function createStartupFileModalBody(options) {
  const surface = createSurface(options.width, options.height);
  fillSurface6(surface, options.theme.surface.drawer);
  paintText4(
    surface,
    options.cwd,
    STARTUP_MODAL_CWD_ROW,
    options.theme.source.get(JEDIT_SOURCE_TOKEN.Comment) ?? options.theme.surface.drawer
  );
  paintText4(
    surface,
    options.copy.currentDirectory,
    STARTUP_MODAL_LIST_LABEL_ROW,
    options.theme.markdown.get(JEDIT_MARKDOWN_TOKEN.HeadingSoft) ?? options.theme.surface.drawer
  );
  paintRows2(surface, options);
  return surface;
}
function paintRows2(surface, options) {
  const visibleRowCount = startupFileVisibleRowCount(surface.height);
  if (options.rows.length === 0) {
    paintText4(
      surface,
      options.copy.empty,
      STARTUP_MODAL_FIRST_FILE_ROW,
      options.theme.source.get(JEDIT_SOURCE_TOKEN.Comment) ?? options.theme.surface.drawer
    );
    return;
  }
  if (visibleRowCount === 0) {
    return;
  }
  const firstRow = firstVisibleRow(options, visibleRowCount);
  const listSurface = browsableListSurface(
    startupFileListState(options, firstRow, visibleRowCount),
    {
      width: surface.width,
      showScrollbar: options.rows.length > visibleRowCount,
      renderItem: ({ item, focused }) => formatTreeLine(item.value.entry, { selected: focused })
    }
  );
  applyToken5(listSurface, options.theme.surface.drawer);
  applySelectedStartupFileRowToken(listSurface, options, firstRow);
  applyStartupFileScrollbarTokens(listSurface, options.theme);
  surface.blit(listSurface, 0, STARTUP_MODAL_FIRST_FILE_ROW);
}
function firstVisibleRow(options, visibleRowCount) {
  const overflow = selectedStartupFileRowIndex(options) - visibleRowCount + 1;
  return Math.max(
    0,
    Math.min(Math.max(0, options.rows.length - visibleRowCount), overflow)
  );
}
function startupFileListState(options, firstRow, visibleRowCount) {
  return {
    items: options.rows.map((row) => ({ label: row.entry.name, value: row })),
    focusIndex: selectedStartupFileRowIndex(options),
    scrollY: firstRow,
    height: visibleRowCount
  };
}
function startupFileVisibleRowCount(height) {
  return Math.max(0, height - STARTUP_MODAL_FIRST_FILE_ROW);
}
function selectedStartupFileRowIndex(options) {
  return Math.max(
    0,
    Math.min(Math.max(0, options.rows.length - 1), options.selectedIndex)
  );
}
function applySelectedStartupFileRowToken(surface, options, firstRow) {
  const selectedRow = selectedStartupFileRowIndex(options) - firstRow;
  if (selectedRow < 0 || selectedRow >= surface.height) {
    return;
  }
  applyRowToken(surface, selectedRow, options.theme.cursor.normal);
}
function applyStartupFileScrollbarTokens(surface, theme) {
  const x = Math.max(0, surface.width - 1);
  for (let y = 0; y < surface.height; y += 1) {
    const cell = surface.get(x, y);
    if (isStartupFileScrollbarChar(cell.char)) {
      surface.set(x, y, {
        ...cell,
        fg: theme.chrome.activeEdge.fg ?? cell.fg,
        fgRGB: theme.chrome.activeEdge.fgRGB ?? cell.fgRGB,
        bg: theme.surface.drawer.bg ?? cell.bg,
        bgRGB: theme.surface.drawer.bgRGB ?? cell.bgRGB,
        modifiers: theme.chrome.activeEdge.modifiers == null ? cell.modifiers : [...theme.chrome.activeEdge.modifiers],
        empty: false
      });
    }
  }
}
function isStartupFileScrollbarChar(char) {
  return char === STARTUP_MODAL_SCROLLBAR_TRACK_CHAR || char === STARTUP_MODAL_SCROLLBAR_THUMB_CHAR;
}
function applyRowToken(surface, row, token) {
  for (let x = 0; x < surface.width; x += 1) {
    const cell = surface.get(x, row);
    surface.set(x, row, {
      ...cell,
      fg: token.fg ?? cell.fg,
      fgRGB: token.fgRGB ?? cell.fgRGB,
      bg: token.bg ?? cell.bg,
      bgRGB: token.bgRGB ?? cell.bgRGB,
      modifiers: token.modifiers == null ? cell.modifiers : [...token.modifiers],
      empty: false
    });
  }
}
function paintText4(surface, text, y, token) {
  if (y < 0 || y >= surface.height) {
    return;
  }
  const line = stringToSurface(fitLine(text, surface.width), surface.width, 1);
  applyToken5(line, token);
  surface.blit(line, 0, y);
}
function fillSurface6(surface, token) {
  surface.fill({
    char: " ",
    fg: token.fg,
    fgRGB: token.fgRGB,
    bg: token.bg,
    bgRGB: token.bgRGB,
    empty: false
  });
}
function applyToken5(surface, token) {
  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      const cell = surface.get(x, y);
      surface.set(x, y, {
        ...cell,
        fg: token.fg ?? cell.fg,
        fgRGB: token.fgRGB ?? cell.fgRGB,
        bg: token.bg ?? cell.bg,
        bgRGB: token.bgRGB ?? cell.bgRGB,
        modifiers: token.modifiers == null ? cell.modifiers : [...token.modifiers],
        empty: false
      });
    }
  }
}
function tokenValue2(token) {
  return {
    hex: colorHex(token.fg) ?? token.hex ?? STARTUP_MODAL_FALLBACK_FOREGROUND,
    bg: colorHex(token.bg) ?? STARTUP_MODAL_FALLBACK_BACKGROUND
  };
}
function clamp013(value) {
  return Number.isFinite(value) ? Math.max(0, Math.min(1, value)) : 0;
}

// src/app/workspace/workspace-command-completion-overlay.ts
var COMMAND_COMPLETION_POPUP_MAX_WIDTH = 64;
var COMMAND_COMPLETION_POPUP_EDGE_INSET = 1;
var COMMAND_COMPLETION_POPUP_MAX_HEIGHT = 8;
var COMMAND_COMPLETION_CURSOR_PREFIX_WIDTH = 1;
var COMMAND_COMPLETION_DEFAULT_ANCHOR_INDEX = 0;
var COMMAND_COMPLETION_COMMAND_LINE_ROWS = 1;
function paintWorkspaceCommandCompletionOverlay(screen, model) {
  if (!shouldRenderCommandLineCompletionPopup(model)) {
    return;
  }
  const popup = commandLineCompletionPopupContext(model);
  if (popup == null) {
    return;
  }
  const geometry = resolveInlineCompletionPopupGeometry({
    items: popup.items,
    width: popup.width,
    maxHeight: COMMAND_COMPLETION_POPUP_MAX_HEIGHT,
    preview: popup.preview,
    anchor: popup.anchor
  });
  screen.blit(
    renderInlineCompletionPopup({
      items: popup.items,
      selectedIndex: model.commandLine.selectedCompletionIndex,
      theme: model.jeditTheme,
      width: popup.width,
      maxHeight: COMMAND_COMPLETION_POPUP_MAX_HEIGHT,
      preview: popup.preview,
      anchor: popup.anchor
    }),
    geometry.x,
    geometry.y
  );
}
function commandLineCompletionPopupContext(model) {
  const items = workspaceCommandLineCompletionItems({
    commandLine: model.commandLine,
    entries: cwdEntries(model),
    i18n: model.i18n,
    hasOpenFile: workspaceHasOpenFile(model)
  });
  if (items.length === 0) {
    return void 0;
  }
  return {
    items,
    preview: workspaceCommandLineCompletionPreview({
      commandLine: model.commandLine,
      entries: cwdEntries(model),
      hasOpenFile: workspaceHasOpenFile(model),
      filePreview: model.commandLineFilePreview
    }),
    width: commandCompletionPopupWidth(model.columns),
    anchor: commandLineCompletionPopupAnchor(model)
  };
}
function commandLineCompletionPopupAnchor(model) {
  return {
    x: commandLineCompletionAnchorIndex(model) + COMMAND_COMPLETION_CURSOR_PREFIX_WIDTH,
    y: model.rows - workspaceFooterRows(model),
    screenWidth: model.columns,
    screenHeight: model.rows - workspaceFooterRows(model) + COMMAND_COMPLETION_COMMAND_LINE_ROWS
  };
}
function commandLineCompletionAnchorIndex(model) {
  return model.commandLine.anchorCursorIndex ?? COMMAND_COMPLETION_DEFAULT_ANCHOR_INDEX;
}
function shouldRenderCommandLineCompletionPopup(model) {
  return model.commandLine.active && model.footerVisible && model.columns >= MIN_COLUMNS && model.rows >= MIN_ROWS;
}
function commandCompletionPopupWidth(columns) {
  return Math.max(
    1,
    Math.min(
      COMMAND_COMPLETION_POPUP_MAX_WIDTH,
      columns - COMMAND_COMPLETION_POPUP_EDGE_INSET * 2
    )
  );
}

// src/ui/theme-variable-token.ts
var JEDIT_THEME_VARIABLE_TOKEN = Object.freeze({
  Info: "info",
  Warning: "warning"
});
function foregroundTokenFromThemeVariable(theme, variableName, fallback) {
  const variable = theme.variables.get(variableName);
  return variable == null ? fallback : foregroundTokenFromColor(variable, fallback);
}
function foregroundTokenFromColor(color2, fallback) {
  return {
    ...fallback,
    fg: color2.hex,
    fgRGB: color2.rgb,
    foregroundEffect: {
      kind: JEDIT_COLOR_EFFECT.Solid,
      from: color2
    },
    foregroundVariables: color2.variableName == null ? [] : [color2.variableName]
  };
}

// src/ui/why-inline-panel.ts
var WHY_INLINE_PANEL_TONE = Object.freeze({
  Info: "info",
  Warning: "warning"
});
var WHY_PANEL_MIN_WIDTH = 1;
var WHY_PANEL_FIRST_ROW = 0;
var WHY_PANEL_TEXT_X = 2;
var WHY_PANEL_RULE_X = 0;
var WHY_PANEL_TITLE_PREFIX = "i ";
var WHY_PANEL_WARNING_PREFIX = "! ";
var WHY_PANEL_WORD_SEPARATOR = " ";
var WHY_PANEL_EMPTY_TEXT = "";
var WHY_PANEL_ROW_STEP = 1;
var WHY_PANEL_MIN_ROWS = 1;
function renderWhyInlinePanel(options) {
  const width = Math.max(WHY_PANEL_MIN_WIDTH, Math.floor(options.width));
  const rows = whyPanelRows(options, width);
  const surface = createSurface(width, rows.length);
  fillSurface7(surface, options.theme.surface.drawer);
  paintRule(surface, whyPanelToneToken(options));
  rows.forEach((row, y) => paintText5(surface, row, y, options.theme.surface.drawer));
  return surface;
}
function whyPanelRows(options, width) {
  const textWidth2 = Math.max(WHY_PANEL_MIN_WIDTH, width - WHY_PANEL_TEXT_X);
  const title = `${whyPanelTitlePrefix(options.tone)}${options.title}`;
  const messageRows = wrapWhyPanelMessage(options.message, textWidth2);
  const detailRows = (options.detailRows ?? []).flatMap((row) => wrapWhyPanelMessage(row, textWidth2));
  const rows = detailRows.length === 0 ? [title, ...messageRows] : [title, messageRows[WHY_PANEL_FIRST_ROW] ?? WHY_PANEL_EMPTY_TEXT, ...detailRows];
  return rows.slice(
    WHY_PANEL_FIRST_ROW,
    Math.max(WHY_PANEL_MIN_ROWS, options.maxRows)
  );
}
function whyPanelTitlePrefix(tone) {
  return tone === WHY_INLINE_PANEL_TONE.Warning ? WHY_PANEL_WARNING_PREFIX : WHY_PANEL_TITLE_PREFIX;
}
function wrapWhyPanelMessage(message2, width) {
  const rows = [];
  for (const rawLine of message2.split("\n")) {
    rows.push(...wrapWhyPanelLine(rawLine, width));
  }
  return rows.length === 0 ? [WHY_PANEL_EMPTY_TEXT] : rows;
}
function wrapWhyPanelLine(line, width) {
  const words = line.split(/\s+/).filter((word) => word.length > 0).flatMap((word) => chunkWhyPanelWord(word, width));
  if (words.length === 0) {
    return [WHY_PANEL_EMPTY_TEXT];
  }
  const rows = [];
  let current = "";
  for (const word of words) {
    const candidate = current.length === 0 ? word : `${current}${WHY_PANEL_WORD_SEPARATOR}${word}`;
    if ([...candidate].length <= width) {
      current = candidate;
    } else if (current.length === 0) {
      rows.push(word);
    } else {
      rows.push(current);
      current = word;
    }
  }
  if (current.length > 0) {
    rows.push(current);
  }
  return rows;
}
function chunkWhyPanelWord(word, width) {
  const characters = [...word];
  const chunks = [];
  for (let offset = 0; offset < characters.length; offset += width) {
    chunks.push(characters.slice(offset, offset + width).join(WHY_PANEL_EMPTY_TEXT));
  }
  return chunks;
}
function fillSurface7(surface, token) {
  surface.fill({
    char: " ",
    fg: token.fg,
    fgRGB: token.fgRGB,
    bg: token.bg,
    bgRGB: token.bgRGB,
    modifiers: token.modifiers == null ? void 0 : [...token.modifiers],
    empty: false
  });
}
function paintRule(surface, token) {
  for (let y = 0; y < surface.height; y += WHY_PANEL_ROW_STEP) {
    const cell = surface.get(WHY_PANEL_RULE_X, y);
    surface.set(WHY_PANEL_RULE_X, y, {
      ...cell,
      char: token.char ?? "\u2502",
      fg: token.fg,
      fgRGB: token.fgRGB,
      bg: token.bg,
      bgRGB: token.bgRGB,
      modifiers: token.modifiers == null ? void 0 : [...token.modifiers],
      empty: false
    });
  }
}
function paintText5(surface, text, y, token) {
  const width = Math.max(WHY_PANEL_MIN_WIDTH, surface.width - WHY_PANEL_TEXT_X);
  const line = stringToSurface(fitLine(text, width), width, WHY_PANEL_MIN_ROWS);
  applyToken6(line, token);
  surface.blit(line, WHY_PANEL_TEXT_X, y);
}
function whyPanelToneToken(options) {
  const baseToken = whyPanelAccentBaseToken(options.theme);
  return options.tone === WHY_INLINE_PANEL_TONE.Warning ? foregroundTokenFromThemeVariable(
    options.theme,
    JEDIT_THEME_VARIABLE_TOKEN.Warning,
    baseToken
  ) : foregroundTokenFromThemeVariable(
    options.theme,
    JEDIT_THEME_VARIABLE_TOKEN.Info,
    baseToken
  );
}
function whyPanelAccentBaseToken(theme) {
  return {
    ...theme.chrome.activeEdge,
    bg: theme.surface.drawer.bg,
    bgRGB: theme.surface.drawer.bgRGB,
    backgroundEffect: theme.surface.drawer.backgroundEffect,
    backgroundVariables: theme.surface.drawer.backgroundVariables
  };
}
function applyToken6(surface, token) {
  for (let y = 0; y < surface.height; y += WHY_PANEL_ROW_STEP) {
    for (let x = 0; x < surface.width; x += WHY_PANEL_ROW_STEP) {
      const cell = surface.get(x, y);
      surface.set(x, y, {
        ...cell,
        fg: token.fg,
        fgRGB: token.fgRGB,
        bg: token.bg,
        bgRGB: token.bgRGB,
        modifiers: token.modifiers == null ? void 0 : [...token.modifiers],
        empty: false
      });
    }
  }
}

// src/app/workspace/workspace-inline-panel-overlay.ts
var INLINE_PANEL_MAX_WIDTH = 74;
var INLINE_PANEL_MAX_ROWS = 12;
var INLINE_PANEL_EDGE_INSET = 1;
var INLINE_PANEL_ROW_STEP = 1;
var INLINE_PANEL_MIN_WIDTH = 1;
function paintWorkspaceInlinePanelOverlay(screen, model, bodyTop, bodyHeight) {
  if (model.inlinePanel == null || model.editor == null) {
    return;
  }
  const placement = inlinePanelPlacement(model, bodyTop, bodyHeight);
  if (placement == null) {
    return;
  }
  const panel = renderWhyInlinePanel({
    title: model.inlinePanel.title,
    message: model.inlinePanel.message,
    detailRows: model.inlinePanel.detailRows,
    tone: model.inlinePanel.tone,
    theme: model.jeditTheme,
    width: placement.width,
    maxRows: INLINE_PANEL_MAX_ROWS
  });
  screen.blit(
    panel,
    placement.x,
    resolveWorkspaceInlinePanelY(placement.anchorY, bodyTop, bodyHeight, panel.height)
  );
}
function inlinePanelPlacement(model, bodyTop, bodyHeight) {
  const editor = model.editor;
  const panel = model.inlinePanel;
  if (editor == null || panel == null) {
    return void 0;
  }
  const layout = resolveWorkspaceLayout(
    model.columns,
    model.fileDrawerProgress,
    model.graftDrawerProgress
  );
  const viewport2 = viewerViewport(layout.viewer.width, bodyHeight);
  const anchorViewportRow = panel.anchorRow - editor.scrollRow;
  if (anchorViewportRow < 0 || anchorViewportRow >= viewport2.height) {
    return void 0;
  }
  const gutterWidth = sourceViewerGutterWidth(editor.lines.length, panel.anchorRow, model.lineNumberMode);
  const textViewportWidth = Math.max(INLINE_PANEL_MIN_WIDTH, viewport2.width - gutterWidth);
  const anchorViewportColumn = panel.anchorColumn - editor.scrollCol;
  if (anchorViewportColumn < 0 || anchorViewportColumn >= textViewportWidth) {
    return void 0;
  }
  const sourceX = layout.viewer.x + VIEWER_LEFT_PAD + gutterWidth + anchorViewportColumn;
  const maxWidth = Math.max(
    INLINE_PANEL_MIN_WIDTH,
    layout.viewer.x + layout.viewer.width - sourceX - INLINE_PANEL_EDGE_INSET
  );
  return {
    x: sourceX,
    anchorY: bodyTop + VIEWER_TOP_PAD + anchorViewportRow,
    width: Math.min(INLINE_PANEL_MAX_WIDTH, maxWidth)
  };
}
function resolveWorkspaceInlinePanelY(anchorY, bodyTop, bodyHeight, panelHeight) {
  const belowY = anchorY + INLINE_PANEL_ROW_STEP;
  const bodyBottom = bodyTop + bodyHeight;
  return belowY + panelHeight <= bodyBottom ? belowY : Math.max(bodyTop, anchorY - panelHeight);
}

// src/app/workspace/viewer-overlays.ts
var STARTUP_FILE_MODAL_I18N_KEYS = Object.freeze({
  Title: FOOTER_COPY.StartupTitle,
  CurrentDirectory: "startupFileModal.current_directory",
  Empty: "startupFileModal.empty"
});
function paintWorkspaceOverlays(screen, model, bodyTop, bodyHeight) {
  paintSettingsOverlay(screen, model, bodyTop, bodyHeight);
  paintStartupFileDrawer(screen, model, bodyTop, bodyHeight);
  paintWorkspaceInlinePanelOverlay(screen, model, bodyTop, bodyHeight);
  paintWorkspaceCommandCompletionOverlay(screen, model);
}
function paintSettingsOverlay(screen, model, bodyTop, bodyHeight) {
  if (!model.settingsOpen) {
    return;
  }
  const settingsWidth = resolveSettingsDrawerWidth(model.columns);
  screen.blit(
    renderSettingsDrawer({
      closeHint: model.leaderCaptureActive ? model.i18n.t(LEADER_SETTINGS_COPY.CaptureHint) : void 0,
      rows: settingsRows(model),
      selectedIndex: model.settingsFocusIndex,
      theme: model.jeditTheme,
      width: settingsWidth,
      height: bodyHeight
    }),
    0,
    bodyTop
  );
  paintSettingsDiagnosticsOverlay(screen, model, settingsWidth, bodyTop, bodyHeight);
}
function paintSettingsDiagnosticsOverlay(screen, model, settingsWidth, bodyTop, bodyHeight) {
  if (!model.settingsDiagnosticsOpen || settingsWidth >= model.columns) {
    return;
  }
  screen.blit(
    renderGraftDiagnosticsPanel({
      report: model.graftDiagnostics,
      loading: model.graftDiagnosticsLoading,
      theme: model.jeditTheme,
      width: Math.min(
        resolveGraftDiagnosticsPanelWidth(model.columns),
        model.columns - settingsWidth
      ),
      height: bodyHeight
    }),
    settingsWidth,
    bodyTop
  );
}
function paintStartupFileDrawer(screen, model, bodyTop, bodyHeight) {
  if (shouldRenderStartupFileDrawer(model)) {
    screen.blit(
      renderStartupFileDrawer({
        cwd: model.cwd,
        rows: startupFileModalRows(cwdEntries(model)),
        selectedIndex: model.startupFileModalSelectedIndex,
        copy: startupFileModalCopy(model),
        theme: model.jeditTheme,
        screenWidth: model.columns,
        screenHeight: bodyHeight,
        progress: model.startupFileDrawerProgress
      }),
      0,
      bodyTop
    );
  }
}
function workspaceFeedbackOverlay(model) {
  if (model.quitConfirmOpen) {
    return renderShellQuitOverlay(model.columns, model.rows);
  }
  return void 0;
}
function startupFileModalCopy(model) {
  return {
    title: model.i18n.t(STARTUP_FILE_MODAL_I18N_KEYS.Title),
    currentDirectory: model.i18n.t(STARTUP_FILE_MODAL_I18N_KEYS.CurrentDirectory),
    empty: model.i18n.t(STARTUP_FILE_MODAL_I18N_KEYS.Empty)
  };
}
function shouldRenderStartupFileDrawer(model) {
  return model.startupFileDrawerProgress > 0 && model.editor == null && model.columns >= MIN_COLUMNS && model.rows >= MIN_ROWS;
}

// src/app/workspace/command-provenance-summaries.ts
function jeditCommandFooterSummary(editor, textAuthority) {
  const event = jeditCommandEventFromEditor(editor, textAuthority);
  return event == null ? void 0 : `last: ${event.summary}`;
}

// src/app/workspace/workspace-footer-posture.ts
var WHY_FOOTER_I18N_KEYS = Object.freeze({
  Head: "footer.evidence.head",
  Tick: "footer.evidence.tick",
  Anchor: "footer.evidence.anchor",
  Coverage: "footer.evidence.coverage",
  Complete: "footer.evidence.complete",
  Partial: "footer.evidence.partial",
  Unavailable: "footer.evidence.unavailable"
});
var WHY_EVIDENCE_COVERAGE = Object.freeze({
  Complete: "COMPLETE",
  Partial: "PARTIAL"
});
function workspaceFooterTextPosture(model) {
  const whyEvidence = workspaceFooterWhyEvidencePosture(model);
  if (whyEvidence != null) {
    return whyEvidence;
  }
  return workspaceFooterAuthorityPosture(model);
}
function workspaceFooterWhyEvidencePosture(model) {
  const evidence = workspaceFooterWhyEvidence(model);
  if (evidence == null) {
    return void 0;
  }
  return [
    `${model.i18n.t(WHY_FOOTER_I18N_KEYS.Head)}=${evidence.headId}`,
    evidenceListPosture(model.i18n.t(WHY_FOOTER_I18N_KEYS.Tick), evidence.tickReceiptIds),
    evidenceListPosture(model.i18n.t(WHY_FOOTER_I18N_KEYS.Anchor), evidence.causalAnchorIds),
    `${model.i18n.t(WHY_FOOTER_I18N_KEYS.Coverage)}=${footerCoverageLabel(model, evidence.coverage)}`
  ].filter((part) => part != null).join(" ");
}
function workspaceBufferDurabilityFooterPosture(durability) {
  return [
    footerIntentPosture(durability.intent),
    footerCausalPosture(durability),
    footerFilePosture(durability.file),
    `git:${durability.localGit.kind}`,
    `remote:${durability.remoteGit.kind}`
  ].join(" | ");
}
function workspaceFooterCommandSummary(model) {
  return jeditCommandFooterSummary(model.editor, model.textAuthority);
}
function workspaceFooterAuthorityPosture(model) {
  return model.textAuthority.kind === WorkspaceTextAuthorityKinds.Opened ? workspaceBufferDurabilityFooterPosture(model.textAuthority.durability) : workspaceTextAuthorityPosture(model.textAuthority);
}
function footerIntentPosture(intent) {
  return intent.kind === WorkspaceBufferIntentDurabilityKinds.Idle ? "intent:idle" : `intent:pending:${intent.status}`;
}
function footerCausalPosture(durability) {
  if (durability.causal.kind !== WorkspaceBufferCausalDurabilityKinds.Admitted) {
    return "causal:unavailable";
  }
  return workspaceBufferFileDirtyReading(durability).kind === WorkspaceBufferFileDirtyKinds.Dirty ? "causal:unsaved" : "causal:admitted";
}
function footerFilePosture(file) {
  return file.kind === WorkspaceBufferFileDurabilityKinds.Saved && file.exportReadingId != null ? "file:exported" : `file:${file.kind}`;
}
function evidenceListPosture(label, ids) {
  return ids.length === 0 ? void 0 : `${label}=${ids.join(",")}`;
}
function footerCoverageLabel(model, coverage) {
  if (coverage === WHY_EVIDENCE_COVERAGE.Complete) {
    return model.i18n.t(WHY_FOOTER_I18N_KEYS.Complete);
  }
  return model.i18n.t(
    coverage === WHY_EVIDENCE_COVERAGE.Partial ? WHY_FOOTER_I18N_KEYS.Partial : WHY_FOOTER_I18N_KEYS.Unavailable
  );
}

// src/app/workspace/workspace-history-commands.ts
function isNormalModeHistoryKey(msg) {
  return msg.key === EditorKeys.U && !msg.ctrl && !msg.alt && !msg.shift || msg.key === EditorKeys.R && msg.ctrl && !msg.alt && !msg.shift;
}
function plannedWorkspaceCommandEventForQueuedEdit(input) {
  if (input.pendingCommandKind !== WorkspaceTextPendingCommandKinds.Vim || input.editor.lastVimEdit == null) {
    return void 0;
  }
  const result = createPlannedJeditCommandEvent({
    editor: input.editor,
    requestId: input.requestId,
    repeat: input.editor.lastVimEdit,
    textAuthority: input.textAuthority
  });
  return "event" in result ? result : void 0;
}

// src/app/workspace/workspace-text-edit-planner.ts
var PLAN_INSERT = "insert";
var PLAN_REPLACE = "replace";
var PLAN_DELETE = "delete";
var PLAN_UNSUPPORTED = "unsupported";
var UNSUPPORTED_SELECTION = "unsupported-selection";
var UNSUPPORTED_EMPTY_BACKSPACE = "empty-backspace";
var UNSUPPORTED_EMPTY_DELETE = "empty-delete";
var UNSUPPORTED_EMPTY_TRANSITION = "empty-transition";
var WorkspaceTextEditPlanKinds = Object.freeze({
  Insert: PLAN_INSERT,
  Replace: PLAN_REPLACE,
  Delete: PLAN_DELETE,
  Unsupported: PLAN_UNSUPPORTED
});
var WorkspaceTextEditPlanUnsupportedReasons = Object.freeze({
  Selection: UNSUPPORTED_SELECTION,
  EmptyBackspace: UNSUPPORTED_EMPTY_BACKSPACE,
  EmptyDelete: UNSUPPORTED_EMPTY_DELETE,
  EmptyTransition: UNSUPPORTED_EMPTY_TRANSITION
});
function planWorkspaceTextInsert(editor, insertText4) {
  const position = editorTextPosition(editor);
  return {
    kind: PLAN_INSERT,
    startByte: byteOffsetForTextPosition(editor.lines, position),
    insertText: insertText4,
    cursorAfter: positionAfterInsertedText(position, insertText4)
  };
}
function planWorkspaceTextBackspace(editor) {
  const position = editorTextPosition(editor);
  const endByte = byteOffsetForTextPosition(editor.lines, position);
  const startByte = previousByteOffset(editor.lines, position);
  return byteOffsetsEqual(startByte, endByte) ? unsupportedPlan(UNSUPPORTED_EMPTY_BACKSPACE) : {
    kind: PLAN_DELETE,
    startByte,
    endByte,
    cursorAfter: previousTextPosition(editor.lines, position)
  };
}
function planWorkspaceTextDeleteUnderCursor(editor) {
  const position = editorTextPosition(editor);
  const startByte = byteOffsetForTextPosition(editor.lines, position);
  const endByte = nextByteOffset(editor.lines, position);
  return byteOffsetsEqual(startByte, endByte) ? unsupportedPlan(UNSUPPORTED_EMPTY_DELETE) : {
    kind: PLAN_DELETE,
    startByte,
    endByte,
    cursorAfter: position
  };
}
function planWorkspaceTextDeleteTransition(editor, nextEditor) {
  const transition = workspaceTextTransition(editor, nextEditor);
  return transition == null || transition.insertText.length > 0 ? unsupportedPlan(UNSUPPORTED_EMPTY_TRANSITION) : {
    kind: PLAN_DELETE,
    startByte: transition.startByte,
    endByte: transition.endByte,
    cursorAfter: transition.cursorAfter
  };
}
function planWorkspaceTextDeleteLine(editor, nextEditor) {
  const range = currentLineRange3(editor);
  return range.startByte === range.endByte ? unsupportedPlan(UNSUPPORTED_EMPTY_TRANSITION) : {
    kind: PLAN_DELETE,
    startByte: range.startByte,
    endByte: range.endByte,
    cursorAfter: editorTextPosition(nextEditor)
  };
}
function planWorkspaceTextReplaceTransition(editor, nextEditor) {
  const transition = workspaceTextTransition(editor, nextEditor);
  return transition == null ? unsupportedPlan(UNSUPPORTED_EMPTY_TRANSITION) : {
    kind: PLAN_REPLACE,
    startByte: transition.startByte,
    endByte: transition.endByte,
    insertText: transition.insertText,
    cursorAfter: transition.cursorAfter
  };
}
function planWorkspaceTextReplaceLine(editor, nextEditor) {
  const range = currentLineRange3(editor);
  return range.startByte === range.endByte ? unsupportedPlan(UNSUPPORTED_EMPTY_TRANSITION) : {
    kind: PLAN_REPLACE,
    startByte: range.startByte,
    endByte: range.endByte,
    insertText: "",
    cursorAfter: editorTextPosition(nextEditor)
  };
}
function editorTextPosition(editor) {
  return {
    row: editor.cursorRow,
    column: editor.cursorCol
  };
}
function currentLineRange3(editor) {
  const row = Math.max(0, Math.min(editor.cursorRow, Math.max(0, editor.lines.length - 1)));
  const line = editor.lines[row] ?? "";
  return {
    startByte: byteOffsetForTextPosition(editor.lines, { row, column: 0 }),
    endByte: byteOffsetForTextPosition(editor.lines, lineEndPosition(editor, row, line))
  };
}
function lineEndPosition(editor, row, line) {
  return row < editor.lines.length - 1 ? { row: row + 1, column: 0 } : { row, column: line.length };
}
function workspaceTextTransition(editor, nextEditor) {
  const before = editorText(editor);
  const after = editorText(nextEditor);
  const prefixLength = commonPrefixLength(before, after);
  const suffixLength = commonSuffixLength(before, after, prefixLength);
  const endIndex = before.length - suffixLength;
  if (prefixLength === endIndex && suffixLength === after.length - prefixLength) {
    return void 0;
  }
  const start = textPositionAtIndex(editor.lines, prefixLength);
  const end = textPositionAtIndex(editor.lines, endIndex);
  return {
    startByte: byteOffsetForTextPosition(editor.lines, start),
    endByte: byteOffsetForTextPosition(editor.lines, end),
    insertText: after.slice(prefixLength, after.length - suffixLength),
    cursorAfter: editorTextPosition(nextEditor)
  };
}
function textPositionAtIndex(lines, index) {
  const position = insertPositionAtIndex(lines, index);
  return {
    row: position.row,
    column: position.col
  };
}
function commonPrefixLength(before, after) {
  let index = 0;
  while (index < before.length && index < after.length && before[index] === after[index]) {
    index += 1;
  }
  return index;
}
function commonSuffixLength(before, after, prefixLength) {
  let length = 0;
  while (shouldExtendCommonSuffix(before, after, prefixLength, length)) {
    length += 1;
  }
  return length;
}
function shouldExtendCommonSuffix(before, after, prefixLength, suffixLength) {
  const beforeIndex = before.length - suffixLength - 1;
  const afterIndex = after.length - suffixLength - 1;
  return beforeIndex >= prefixLength && afterIndex >= prefixLength && before[beforeIndex] === after[afterIndex];
}
function unsupportedPlan(reason) {
  return {
    kind: PLAN_UNSUPPORTED,
    reason
  };
}

// src/app/workspace/workspace-production-edit-proposal.ts
var INSERT_TAB_TEXT2 = "  ";
var INSERT_NEWLINE_TEXT = "\n";
var INSERT_SPACE_TEXT = " ";
var LOWERCASE_A2 = "a";
var LOWERCASE_Z2 = "z";
var SINGLE_CHARACTER_KEY_LENGTH2 = 1;
var SPECIAL_INSERT_TEXT_BY_KEY = /* @__PURE__ */ new Map([
  [EditorKeys.Enter, INSERT_NEWLINE_TEXT],
  [EditorKeys.Tab, INSERT_TAB_TEXT2],
  [EditorKeys.Space, INSERT_SPACE_TEXT]
]);
function canEditorTabIndent(model) {
  return !hasFocusablePeers(focusCycleState(model));
}
function productionInsertEditProposal(msg, model) {
  const editor = model.editor;
  if (editor == null) {
    return void 0;
  }
  const insertText4 = insertTextFromKey(msg, model);
  if (insertText4 != null) {
    return { plan: planWorkspaceTextInsert(editor, insertText4) };
  }
  if (msg.key === EditorKeys.Backspace) {
    return { plan: planWorkspaceTextBackspace(editor) };
  }
  return msg.key === EditorKeys.Delete ? { plan: planWorkspaceTextDeleteUnderCursor(editor) } : void 0;
}
function insertTextFromKey(msg, model) {
  if (msg.ctrl || msg.alt || msg.key === EditorKeys.Tab && !canEditorTabIndent(model)) {
    return void 0;
  }
  const special = SPECIAL_INSERT_TEXT_BY_KEY.get(msg.key);
  return special ?? singleCharacterTextFromKey(msg);
}
function singleCharacterTextFromKey(msg) {
  if (msg.key.length !== SINGLE_CHARACTER_KEY_LENGTH2) {
    return void 0;
  }
  return shouldUppercaseKey(msg) ? msg.key.toUpperCase() : msg.key;
}
function shouldUppercaseKey(msg) {
  return msg.shift && msg.key >= LOWERCASE_A2 && msg.key <= LOWERCASE_Z2;
}

// src/app/workspace/viewer-key.ts
function updateViewerFromKey(msg, model, sourceHighlighter, productionTextSession) {
  if (model.editor == null) {
    return [model, []];
  }
  const viewport2 = editorViewport(model);
  if (model.viewMode === ViewModes.Preview) {
    return [{
      ...model,
      editor: scrollPreview(model.editor, msg, viewport2.height)
    }, []];
  }
  const productionEdit = updateProductionTextEditFromKey(msg, model, productionTextSession);
  if (productionEdit != null) {
    return productionEdit;
  }
  const canTabIndent = canEditorTabIndent(model);
  const editor = model.editor.mode === EditorModes.Insert ? updateInsertMode(model.editor, msg, {
    viewportWidth: viewport2.width,
    viewportHeight: viewport2.height,
    allowTabIndent: canTabIndent
  }) : updateNormalMode(model.editor, msg, viewport2.width, viewport2.height);
  const next = {
    ...model,
    editor
  };
  return shouldRefreshSourceHighlight(model.editor, editor) ? beginWorkspaceSourceHighlightRefresh(next, viewport2, sourceHighlighter) : [next, []];
}
function updateProductionTextEditFromKey(msg, model, productionTextSession) {
  if (model.textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened || model.editor == null) {
    return void 0;
  }
  const editor = model.editor;
  if (editor.mode === EditorModes.Insert) {
    return productionInsertModeEdit(msg, model, productionTextSession);
  }
  return productionNormalModeEdit(msg, model, productionTextSession, editor);
}
function productionNormalModeEdit(msg, model, productionTextSession, editor) {
  const normalEdit = productionNormalModeLocalEdit(msg, model, productionTextSession, editor);
  if (normalEdit != null) {
    return normalEdit;
  }
  const deleteEdit = normalModeDeleteEdit(msg, model, productionTextSession);
  if (deleteEdit != null) {
    return deleteEdit;
  }
  return productionNormalModeNavigation(msg, model, productionTextSession, editor);
}
function productionNormalModeLocalEdit(msg, model, productionTextSession, editor) {
  if (isNormalModeHistoryKey(msg)) {
    return [model, []];
  }
  const viewport2 = editorViewport(model);
  const moved = updateNormalMode(editor, msg, viewport2.width, viewport2.height);
  if (moved.lines === editor.lines) {
    return void 0;
  }
  if (hasPendingProductionTextProposal(model)) {
    return [model, []];
  }
  const plan = normalModeLinePlan(msg, editor, moved) ?? normalModeTransitionPlan(editor, moved);
  const queuedModel = {
    ...model,
    editor: editorWithQueuedVimState(editor, moved)
  };
  return plan.kind === WorkspaceTextEditPlanKinds.Unsupported ? [model, []] : queueProductionTextPlan(
    queuedModel,
    productionTextSession,
    plan,
    {
      pendingCommandKind: WorkspaceTextPendingCommandKinds.Vim,
      commandEventEditor: moved
    }
  );
}
function editorWithQueuedVimState(admitted, moved) {
  return {
    ...admitted,
    mode: moved.mode,
    pendingNormal: moved.pendingNormal,
    pendingVimKeys: moved.pendingVimKeys,
    register: moved.register,
    registers: moved.registers,
    lastVimEdit: moved.lastVimEdit,
    marks: moved.marks,
    lastSearch: moved.lastSearch
  };
}
function normalModeLinePlan(msg, editor, moved) {
  if (msg.ctrl || msg.alt || msg.shift) {
    return void 0;
  }
  if (editor.pendingNormal === PendingNormals.Delete && msg.key === EditorKeys.D) {
    return planWorkspaceTextDeleteLine(editor, moved);
  }
  return editor.pendingNormal === PendingNormals.Change && msg.key === EditorKeys.C ? planWorkspaceTextReplaceLine(editor, moved) : void 0;
}
function normalModeTransitionPlan(editor, moved) {
  return moved.mode === EditorModes.Insert ? planWorkspaceTextReplaceTransition(editor, moved) : planWorkspaceTextDeleteTransition(editor, moved);
}
function normalModeDeleteEdit(msg, model, productionTextSession) {
  return msg.key === EditorKeys.X && !msg.ctrl && !msg.alt ? productionDeleteUnderCursor(model, productionTextSession) : void 0;
}
function productionNormalModeNavigation(msg, model, productionTextSession, editor) {
  const viewport2 = editorViewport(model);
  const moved = updateNormalMode(editor, msg, viewport2.width, viewport2.height);
  if (moved.lines !== editor.lines) {
    return [model, []];
  }
  return moved !== editor ? updateProductionTextView(model, productionTextSession, moved) : void 0;
}
function productionInsertModeEdit(msg, model, productionTextSession) {
  return productionInsertMutation(msg, model, productionTextSession) ?? productionInsertNavigation(msg, model, productionTextSession);
}
function productionInsertMutation(msg, model, productionTextSession) {
  const proposal = productionInsertEditProposal(msg, model);
  if (proposal == null) {
    return void 0;
  }
  if (hasPendingProductionTextProposal(model)) {
    return [model, []];
  }
  return proposal.plan.kind === WorkspaceTextEditPlanKinds.Unsupported ? [model, []] : queueProductionTextPlan(
    model,
    productionTextSession,
    proposal.plan
  );
}
function productionInsertNavigation(msg, model, productionTextSession) {
  const editor = model.editor;
  if (editor == null) {
    return void 0;
  }
  const viewport2 = editorViewport(model);
  const moved = updateInsertMode(editor, msg, {
    viewportWidth: viewport2.width,
    viewportHeight: viewport2.height,
    allowTabIndent: canEditorTabIndent(model)
  });
  if (moved.lines !== editor.lines) {
    return [model, []];
  }
  return moved !== editor ? updateProductionTextView(model, productionTextSession, moved) : void 0;
}
function updateProductionTextView(model, productionTextSession, editor) {
  const nextModel = { ...model, editor };
  if (model.textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened || model.textAuthority.cache == null || editor.scrollRow === model.editor?.scrollRow) {
    return [nextModel, []];
  }
  const requestId = model.textRequestId + 1;
  return [{
    ...nextModel,
    textRequestId: requestId
  }, [
    createWorkspaceTextReadCmd({
      requestId,
      filePath: model.textAuthority.filePath,
      bufferId: model.textAuthority.bufferId,
      ...model.textAuthority.cache.textBasis,
      productionTextSession,
      atMs: model.time,
      aperture: workspaceTextApertureFromEditor(editor, editorViewport(nextModel).height)
    })
  ]];
}
function productionDeleteUnderCursor(model, productionTextSession) {
  const editor = model.editor;
  if (editor == null) {
    return void 0;
  }
  const plan = planWorkspaceTextDeleteUnderCursor(editor);
  return plan.kind === WorkspaceTextEditPlanKinds.Unsupported ? [model, []] : queueProductionTextPlan(
    model,
    productionTextSession,
    plan
  );
}
function queueProductionTextPlan(model, productionTextSession, plan, provenance) {
  if (plan.kind === WorkspaceTextEditPlanKinds.Insert) {
    return queueProductionTextEdit(model, productionTextSession, {
      kind: WorkspaceTextEditCommandKinds.Insert,
      startByte: plan.startByte,
      insertText: plan.insertText,
      cursorAfter: plan.cursorAfter
    }, provenance);
  }
  return plan.kind === WorkspaceTextEditPlanKinds.Replace ? queueProductionTextEdit(model, productionTextSession, {
    kind: WorkspaceTextEditCommandKinds.Replace,
    startByte: plan.startByte,
    endByte: plan.endByte,
    insertText: plan.insertText,
    cursorAfter: plan.cursorAfter
  }, provenance) : queueProductionTextEdit(model, productionTextSession, {
    kind: WorkspaceTextEditCommandKinds.Delete,
    startByte: plan.startByte,
    endByte: plan.endByte,
    cursorAfter: plan.cursorAfter
  }, provenance);
}
function queueProductionTextEdit(model, productionTextSession, edit, provenance) {
  if (model.textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened || model.editor == null) {
    return [model, []];
  }
  const requestId = model.textRequestId + 1;
  const editor = model.editor;
  const queuedModel = model;
  const viewport2 = editorViewport(queuedModel);
  const textAuthority = textAuthorityForQueuedEdit(model.textAuthority, editor, requestId, provenance);
  const base = {
    requestId,
    filePath: model.textAuthority.filePath,
    bufferId: model.textAuthority.bufferId,
    productionTextSession,
    atMs: model.time,
    aperture: workspaceTextApertureFromEditor(editor, viewport2.height),
    changeBasisHeadId: workspaceCausalGutterBasisHeadId(model.causalGutterBasis, model.textAuthority.durability)
  };
  return [{
    ...queuedModel,
    textRequestId: requestId,
    textAuthority
  }, [
    createWorkspaceTextEditCmd({
      ...base,
      ...provenance?.pendingCommandKind == null ? {} : { provenanceKind: provenance.pendingCommandKind },
      ...edit
    })
  ]];
}
function textAuthorityForQueuedEdit(authority, editor, requestId, provenance) {
  const pendingCommandKind = provenance?.pendingCommandKind;
  const pendingAuthority = workspaceTextAuthorityWithPendingEdit(authority, requestId, pendingCommandKind);
  const pendingCommandEvent = plannedWorkspaceCommandEventForQueuedEdit({
    editor: provenance?.commandEventEditor ?? editor,
    pendingCommandKind,
    requestId,
    textAuthority: pendingAuthority
  });
  return workspaceTextAuthorityWithPendingEdit(authority, requestId, pendingCommandKind, pendingCommandEvent);
}
function hasPendingProductionTextProposal(model) {
  if (model.textAuthority.kind !== WorkspaceTextAuthorityKinds.Opened) {
    return false;
  }
  return model.textAuthority.pendingIntentStatus === WorkspaceTextIntentStatuses.Predicted || model.textAuthority.pendingIntentStatus === WorkspaceTextIntentStatuses.Submitted;
}

// src/app/workspace/viewer.ts
var COMMAND_LINE_WARNING_VARIABLE = "warning";
var COMMAND_LINE_ERROR_FALLBACK_BACKGROUND = "#6f1d1b";
var COMMAND_LINE_ERROR_FALLBACK_FOREGROUND = "#ffeef0";
var COMMAND_LINE_ERROR_FALLBACK_BACKGROUND_RGB = [111, 29, 27];
var CURSOR_POSITION_DISPLAY_OFFSET = 1;
function createWorkspaceRenderer() {
  const viewerContent = createViewerContentRenderer();
  return (model) => renderWorkspaceWithViewer(model, viewerContent);
}
function renderWorkspaceWithViewer(model, viewerContent) {
  const screen = createSurface(model.columns, model.rows);
  fillSurface4(screen, model.jeditTheme.surface.workspace);
  if (model.columns < MIN_COLUMNS || model.rows < MIN_ROWS) {
    screen.blit(renderSmallTerminalNotice(model.columns, model.rows), 0, 0);
    return renderFeedback(screen, model);
  }
  const bodyTop = WORKSPACE_BODY_TOP_OFFSET;
  const bodyHeight = workspaceBodyHeight(model);
  const layout = resolveWorkspaceLayout(
    model.columns,
    model.fileDrawerProgress,
    model.graftDrawerProgress
  );
  paintWorkspaceTitle(screen, model);
  screen.blit(viewerContent.renderViewer(model, layout.viewer.width, bodyHeight), layout.viewer.x, bodyTop);
  paintWorkspaceDrawers(screen, model, layout, bodyTop, bodyHeight);
  paintWorkspaceFocusEdge(screen, model, layout, bodyTop, bodyHeight);
  paintWorkspaceFooter(screen, model);
  paintWorkspaceOverlays(screen, model, bodyTop, bodyHeight);
  return renderFeedback(screen, model);
}
function paintWorkspaceTitle(screen, model) {
  const title = stringToSurface(centerLine(activeWorkspaceTitle({
    cwd: model.cwd,
    editorPath: model.editor?.path,
    editorDirty: model.editor?.dirty ?? false,
    selectedEntry: model.entries[model.selectedIndex]
  }), model.columns), model.columns, 1);
  applyTitleToken(title, model.jeditTheme.surface.header);
  screen.blit(title, 0, 0);
}
function paintWorkspaceDrawers(screen, model, layout, bodyTop, bodyHeight) {
  if (layout.fileDrawer.width > 0) {
    screen.blit(renderDrawer(DrawerKinds.Files, model, layout.fileDrawer.width, bodyHeight), layout.fileDrawer.x, bodyTop);
  }
  if (layout.graftDrawer.width > 0) {
    screen.blit(renderDrawer(DrawerKinds.Graft, model, layout.graftDrawer.width, bodyHeight), layout.graftDrawer.x, bodyTop);
  }
}
function paintWorkspaceFocusEdge(screen, model, layout, bodyTop, bodyHeight) {
  paintActivePaneEdge(screen, layout, {
    focusPane: model.focusPane,
    fileDrawerOpen: model.fileDrawerOpen,
    graftDrawerOpen: model.graftDrawerOpen,
    hasEditor: model.editor != null
  }, model.jeditTheme.chrome.activeEdge, {
    top: bodyTop,
    height: bodyHeight
  });
}
function paintWorkspaceFooter(screen, model) {
  if (workspaceFooterRows(model) > 0) {
    screen.blit(
      renderWorkspaceFooter({
        footerPresentation: workspaceFooterPresentation(model),
        i18n: model.i18n,
        focusPane: model.focusPane,
        fileDrawerOpen: model.fileDrawerOpen,
        fileSearchEditing: model.fileSearchEditing,
        graftDrawerOpen: model.graftDrawerOpen,
        viewMode: model.viewMode,
        markdownPreviewActive: isWorkspaceMarkdownPreviewAvailable(model),
        editorMode: model.editor?.mode,
        editorCursorPosition: workspaceFooterCursorPosition(model),
        pendingNormal: model.editor?.pendingNormal,
        settingsOpen: model.settingsOpen,
        leaderCaptureActive: model.leaderCaptureActive,
        cwd: model.cwd,
        selectedEntry: model.entries[model.selectedIndex],
        editorPath: model.editor?.path,
        textPosture: workspaceFooterTextPosture(model),
        graftPath: model.graftInfo?.path,
        graftSelection: selectedGraftSelection(model),
        commandLine: model.commandLine,
        commandLineError: commandLineErrorToken(model),
        commandSummary: workspaceFooterCommandSummary(model)
      }, model.columns, model.jeditTheme.surface.footer),
      0,
      model.rows - workspaceFooterRows(model)
    );
  }
}
function workspaceFooterCursorPosition(model) {
  const editor = model.editor;
  return editor == null ? void 0 : {
    line: editor.cursorRow + CURSOR_POSITION_DISPLAY_OFFSET,
    col: editor.cursorCol + CURSOR_POSITION_DISPLAY_OFFSET
  };
}
function selectedGraftSelection(model) {
  const selected = model.graftInfo?.outlineItems[model.graftSelectedIndex];
  if (selected == null) {
    return void 0;
  }
  return {
    kind: selected.kind,
    name: selected.name,
    startLine: selected.startLine
  };
}
function commandLineErrorToken(model) {
  const warning = model.jeditTheme.variables.get(COMMAND_LINE_WARNING_VARIABLE);
  return warning == null ? fallbackCommandLineErrorToken() : warningCommandLineErrorToken(model, warning);
}
function fallbackCommandLineErrorToken() {
  return {
    fg: COMMAND_LINE_ERROR_FALLBACK_FOREGROUND,
    bg: COMMAND_LINE_ERROR_FALLBACK_BACKGROUND,
    bgRGB: COMMAND_LINE_ERROR_FALLBACK_BACKGROUND_RGB,
    foregroundVariables: [],
    backgroundVariables: []
  };
}
function applyTitleToken(surface, token) {
  for (let y = 0; y < surface.height; y += 1) {
    for (let x = 0; x < surface.width; x += 1) {
      const cell = surface.get(x, y);
      surface.set(x, y, {
        ...cell,
        fg: token.fg ?? cell.fg,
        fgRGB: token.fgRGB ?? cell.fgRGB,
        bg: token.bg ?? cell.bg,
        bgRGB: token.bgRGB ?? cell.bgRGB,
        modifiers: token.modifiers == null ? cell.modifiers : [...token.modifiers],
        empty: false
      });
    }
  }
}
function warningCommandLineErrorToken(model, warning) {
  return {
    ...model.jeditTheme.surface.footer,
    fg: model.jeditTheme.surface.workspace.bg ?? COMMAND_LINE_ERROR_FALLBACK_BACKGROUND,
    bg: warning.hex,
    bgRGB: warning.rgb,
    foregroundVariables: [],
    backgroundVariables: [COMMAND_LINE_WARNING_VARIABLE]
  };
}
function renderFeedback(screen, model) {
  return compositeFeedback(screen, model.notifications, model.columns, model.rows, workspaceFeedbackOverlay(model));
}

// src/app/workspace/focused-pane-key-bindings.ts
function workspaceDrawerHasFocus(model) {
  return model.focusPane === FocusPanes.Files && model.fileDrawerOpen || model.focusPane === FocusPanes.Graft && model.graftDrawerOpen;
}
function updateFocusedPaneKey(msg, model, context) {
  if (model.focusPane === FocusPanes.Files && model.fileDrawerOpen) {
    return updateTreeFromKey(msg, model, context.nowMs, context.deps);
  }
  if (model.focusPane === FocusPanes.Graft && model.graftDrawerOpen) {
    return updateGraftDrawerFromKey(msg, model, (nextModel, options) => beginGraftRefresh(nextModel, options, context.deps.graftSession));
  }
  return updateViewerFromKey(
    msg,
    model,
    context.deps.sourceHighlighter,
    context.deps.productionTextSession
  );
}

// src/app/workspace/drawer.ts
function openDrawer(model, kind, beginGraftRefresh2, createDrawerAnimationCmd) {
  if (kind === DrawerKinds.Graft) {
    return openGraftDrawer(model, beginGraftRefresh2, createDrawerAnimationCmd);
  }
  return openFileDrawer(model, createDrawerAnimationCmd);
}
function openGraftDrawer(model, beginGraftRefresh2, createDrawerAnimationCmd) {
  const [next, cmds] = beginGraftRefresh2({
    ...withFocusPane({ ...model, graftDrawerOpen: true, fileSearchEditing: false }, FocusPanes.Graft)
  }, { force: false });
  if (model.graftDrawerOpen) {
    return [next, cmds];
  }
  return [
    next,
    [...drawerAnimation(DrawerKinds.Graft, model.graftDrawerProgress, 1, createDrawerAnimationCmd), ...cmds]
  ];
}
function openFileDrawer(model, createDrawerAnimationCmd) {
  const next = withFocusPane({
    ...model,
    fileDrawerOpen: true,
    fileSearchEditing: false
  }, FocusPanes.Files);
  if (model.fileDrawerOpen) {
    return [next, []];
  }
  return [
    next,
    drawerAnimation(DrawerKinds.Files, model.fileDrawerProgress, 1, createDrawerAnimationCmd)
  ];
}
function toggleDrawer(model, kind, beginGraftRefresh2, createDrawerAnimationCmd) {
  if (kind === DrawerKinds.Files && model.fileDrawerOpen || kind === DrawerKinds.Graft && model.graftDrawerOpen) {
    return closeDrawer(model, kind, createDrawerAnimationCmd);
  }
  return openDrawer(model, kind, beginGraftRefresh2, createDrawerAnimationCmd);
}
function closeDrawer(model, kind, createDrawerAnimationCmd) {
  const next = kind === DrawerKinds.Files ? { ...model, fileDrawerOpen: false, fileSearchEditing: false, fileHoveredIndex: void 0 } : { ...model, graftDrawerOpen: false, fileSearchEditing: false };
  const focusState = {
    fileDrawerOpen: kind === DrawerKinds.Files ? false : next.fileDrawerOpen,
    graftDrawerOpen: kind === DrawerKinds.Graft ? false : next.graftDrawerOpen,
    hasEditor: next.editor != null
  };
  return [
    withFocusPane(next, defaultFocusPane(focusState)),
    drawerAnimation(
      kind,
      drawerProgress(model, kind),
      0,
      createDrawerAnimationCmd
    )
  ];
}
function drawerProgress(model, kind) {
  return kind === DrawerKinds.Files ? model.fileDrawerProgress : model.graftDrawerProgress;
}
function drawerAnimation(kind, from, to, createDrawerAnimationCmd) {
  return createDrawerAnimationCmd(kind, from, to);
}

// src/app/workspace/editor-state.ts
function insertModeActive(model) {
  return model.focusPane === FocusPanes.Editor && model.viewMode === ViewModes.Source && model.editor?.mode === EditorModes.Insert;
}

// src/app/workspace/workspace-view-mode-keys.ts
function updateThemeKey(msg, model) {
  if (!msg.ctrl || msg.alt || msg.key !== JEDIT_THEME_TOGGLE_KEY) {
    return void 0;
  }
  return [{ ...model, jeditTheme: nextJeditTheme(model.jeditTheme) }, []];
}
function updateMarkdownPreviewKey(msg, model, context) {
  return msg.key === JEDIT_MARKDOWN_PREVIEW_TOGGLE_KEY ? toggleMarkdownPreview(model, context.deps.sourceHighlighter) : void 0;
}

// src/app/workspace/global-key-bindings.ts
function updateQuitConfirmationKey(msg, model) {
  if (!model.quitConfirmOpen) {
    return void 0;
  }
  if (isShellQuitConfirmAccept(msg)) {
    return [{ ...model, quitConfirmOpen: false }, [quit()]];
  }
  if (isShellQuitConfirmDismiss(msg)) {
    return [{ ...model, quitConfirmOpen: false }, []];
  }
  return [model, []];
}
function updateGlobalWorkspaceKey(msg, model, context) {
  return updatePerfWorkspaceKey(msg, model) ?? updateQuitKey(msg, model) ?? updateFooterKey(msg, model) ?? updateSaveKey(msg, model, context) ?? updateThemeKey(msg, model) ?? updateFocusKey(msg, model) ?? updateDrawerKey(msg, model, context) ?? updateMarkdownPreviewKey(msg, model, context);
}
function updatePerfWorkspaceKey(msg, model) {
  if (msg.key !== WorkspaceKeys.Backtick) {
    return void 0;
  }
  return [model, [() => ({ type: WorkspaceMessageTypes.TogglePerf })]];
}
function updateHardGlobalWorkspaceKey(msg, model) {
  return updateForceQuitWorkspaceKey(msg, model) ?? updatePerfWorkspaceKey(msg, model);
}
function updateForceQuitWorkspaceKey(msg, model) {
  return msg.ctrl && msg.key === WorkspaceKeys.C ? [model, [quit()]] : void 0;
}
function updateQuitKey(msg, model) {
  return updateForceQuitWorkspaceKey(msg, model) ?? (!insertModeActive(model) && isPlainShellQuitRequest(msg) ? [{ ...model, quitConfirmOpen: true }, []] : void 0);
}
function isPlainShellQuitRequest(msg) {
  return isShellQuitRequest(msg) && msg.key === WorkspaceKeys.Q;
}
function updateFooterKey(msg, model) {
  if (insertModeActive(model) || !isFooterToggleKey(msg)) {
    return void 0;
  }
  return [{ ...model, footerVisible: !model.footerVisible }, []];
}
function updateFocusKey(msg, model) {
  const focusState = focusCycleState(model);
  if (msg.key !== WorkspaceKeys.Tab || !hasFocusablePeers(focusState)) {
    return void 0;
  }
  return [{ ...model, focusPane: cycleFocusPane(focusState), fileSearchEditing: false }, []];
}
function updateDrawerKey(msg, model, context) {
  const kind = drawerKindFromToggleKey(msg);
  if (kind != null) {
    return toggleWorkspaceDrawer(model, kind, context);
  }
  return updateEscapeKey(msg, model, context);
}
function drawerKindFromToggleKey(msg) {
  if (isCtrlWorkspaceKey(msg, WorkspaceKeys.B)) {
    return DrawerKinds.Files;
  }
  if (isCtrlWorkspaceKey(msg, WorkspaceKeys.G)) {
    return DrawerKinds.Graft;
  }
  return void 0;
}
function isCtrlWorkspaceKey(msg, key) {
  return msg.ctrl === true && msg.alt !== true && msg.key === key;
}
function updateEscapeKey(msg, model, context) {
  if (msg.key !== WorkspaceKeys.Escape) {
    return void 0;
  }
  if (model.focusPane === FocusPanes.Files && model.fileDrawerOpen) {
    return closeDrawer(model, DrawerKinds.Files, context.createDrawerAnimationCmd);
  }
  if (model.focusPane === FocusPanes.Graft && model.graftDrawerOpen) {
    return closeDrawer(model, DrawerKinds.Graft, context.createDrawerAnimationCmd);
  }
  return void 0;
}
function toggleWorkspaceDrawer(model, kind, context) {
  return toggleDrawer(model, kind, (nextModel, options) => beginGraftRefresh(nextModel, options, context.deps.graftSession), context.createDrawerAnimationCmd);
}

// src/app/workspace/leader-key-capture.ts
var FORCE_QUIT_KEY = "c";
function updateLeaderKeyCapture(msg, model, context) {
  if (!captureHasFocus(model) || isForceQuit(msg)) {
    return void 0;
  }
  if (msg.key === LEADER_INPUT_KEYS.Escape || msg.key === JEDIT_SETTINGS_TOGGLE_KEY) {
    return [cancelLeaderCapture(msg, model), []];
  }
  const value = msg.key === LEADER_INPUT_KEYS.Space ? LEADER_INPUT_KEYS.LiteralSpace : msg.key;
  const leader = captureKey(msg, value);
  return leader == null ? [{ ...model, leaderCaptureInvalid: true }, []] : [saveLeader(model, leader, context), []];
}
function cancelLeaderCapture(msg, model) {
  return {
    ...model,
    settingsOpen: msg.key !== JEDIT_SETTINGS_TOGGLE_KEY,
    leaderCaptureActive: false,
    leaderCaptureInvalid: false
  };
}
function saveLeader(model, leader, context) {
  const port = context.deps.jimSettings;
  const issue = port == null ? { kind: JimSettingsIssueKinds.Unavailable } : port.saveLeader(leader);
  return {
    ...model,
    leaderKey: issue == null ? leader : model.leaderKey,
    leaderCaptureActive: false,
    leaderCaptureInvalid: false,
    leaderSettingsIssue: issue
  };
}
function captureHasFocus(model) {
  return model.settingsOpen && model.leaderCaptureActive;
}
function isForceQuit(msg) {
  return msg.ctrl === true && msg.key === FORCE_QUIT_KEY;
}
function captureKey(msg, value) {
  return msg.ctrl || msg.alt || msg.shift ? void 0 : LeaderKey.from(value);
}

// src/app/workspace/settings-key-bindings.ts
var SETTINGS_TOAST_SEPARATOR = " -> ";
var SETTINGS_TOAST_I18N_KEYS = Object.freeze({
  ChangedTitle: "settings.toast.changed_title",
  ValueOn: "settings.values.on",
  ValueOff: "settings.values.off"
});
function updateSettingsKey(msg, model, context) {
  const captured = updateLeaderKeyCapture(msg, model, context);
  if (captured != null) {
    return withSettingsChangeToast(model, settingsRows(model), captured, context);
  }
  if (msg.key === JEDIT_SETTINGS_TOGGLE_KEY) {
    return [{
      ...model,
      settingsOpen: !model.settingsOpen,
      fileSearchEditing: false,
      settingsFocusIndex: 0,
      settingsDiagnosticsOpen: false,
      leaderCaptureActive: false
    }, []];
  }
  if (model.settingsOpen) {
    if (model.settingsDiagnosticsOpen) {
      return updateDiagnosticsPanelKey(msg, model, context);
    }
    const rows = settingsRows(model);
    return withSettingsChangeToast(
      model,
      rows,
      updateJeditSettingsFromKey(
        msg,
        model,
        rows,
        workspaceSettingsHandlers(settingsHandlerContext(context))
      ),
      context
    );
  }
  return void 0;
}
function settingsHandlerContext(context) {
  return {
    sourceHighlighter: context.deps.sourceHighlighter,
    footerPreferences: context.deps.footerPreferences,
    nowMs: context.nowMs,
    createNotificationTickCmd: context.createNotificationTickCmd,
    graftDiagnostics: context.deps.graftDiagnostics,
    productionTextSession: context.deps.productionTextSession
  };
}
function withSettingsChangeToast(before, rows, result, context) {
  const [after, commands] = result;
  const message2 = settingsChangeMessage(before, after, rows);
  if (message2 == null) {
    return result;
  }
  const [notified, toastCommands] = pushNotificationToast(
    after,
    {
      title: after.i18n.t(SETTINGS_TOAST_I18N_KEYS.ChangedTitle),
      message: message2,
      variant: NotificationVariants.Toast,
      tone: NotificationTones.Info,
      placement: NotificationPlacements.LowerRight
    },
    context.nowMs(),
    context.createNotificationTickCmd
  );
  return [notified, [...commands, ...toastCommands]];
}
function settingsChangeMessage(before, after, beforeRows) {
  const beforeRow = beforeRows[before.settingsFocusIndex];
  if (beforeRow == null) {
    return void 0;
  }
  const afterRow = settingsRows(after).find((row) => row.id === beforeRow.id);
  const beforeValue = settingRowValue(uncapturedLeaderRow(before, beforeRow), before.i18n);
  const afterValue = afterRow == null ? beforeValue : settingRowValue(uncapturedLeaderRow(after, afterRow), after.i18n);
  return beforeValue === afterValue ? void 0 : `${beforeRow.label}: ${beforeValue}${SETTINGS_TOAST_SEPARATOR}${afterValue}`;
}
function uncapturedLeaderRow(model, row) {
  return row.id === LEADER_SETTING_ROW_ID ? settingsRows({ ...model, leaderCaptureActive: false }).find((candidate) => candidate.id === row.id) ?? row : row;
}
function settingRowValue(row, i18n) {
  if (row.valueLabel.length > 0) {
    return row.valueLabel;
  }
  return i18n.t(row.checked === true ? SETTINGS_TOAST_I18N_KEYS.ValueOn : SETTINGS_TOAST_I18N_KEYS.ValueOff);
}
function updateDiagnosticsPanelKey(msg, model, context) {
  if (msg.key === WorkspaceKeys.Escape) {
    return [{ ...model, settingsDiagnosticsOpen: false }, []];
  }
  if (msg.key === JEDIT_SETTINGS_CLOSE_KEY) {
    return [{ ...model, settingsOpen: false, settingsDiagnosticsOpen: false }, []];
  }
  return isDiagnosticsRefreshKey(msg) ? beginGraftDiagnosticsRefresh(model, context.deps.graftDiagnostics) : [model, []];
}
function isDiagnosticsRefreshKey(msg) {
  return msg.key === WorkspaceKeys.Enter || msg.key === WorkspaceKeys.Return || msg.key === WorkspaceKeys.Space;
}

// src/app/workspace/startup-file-modal-key-bindings.ts
var STARTUP_FILE_MODAL_SELECTION_STEP = 1;
function updateStartupFileModalKey(msg, model, context) {
  if (isStartupIntroSkipKey(msg) && isStartupIntroSkipCandidate(model)) {
    return [completeStartupIntro(model), []];
  }
  if (isStartupFileModalReopenKey(msg) && isStartupFileModalReopenCandidate(model)) {
    return [model, []];
  }
  if (!model.startupFileModalOpen || model.editor != null) {
    return void 0;
  }
  return updateOpenStartupFileModalKey(msg, model, context);
}
function updateOpenStartupFileModalKey(msg, model, context) {
  if (msg.key === WorkspaceKeys.Escape) {
    return [
      dismissStartupFileModal(model),
      context.createStartupFileDrawerAnimationCmd(
        model.startupFileDrawerProgress,
        0
      )
    ];
  }
  if (isStartupFileModalNextKey(msg)) {
    return [
      moveStartupFileModalSelection(model, STARTUP_FILE_MODAL_SELECTION_STEP),
      []
    ];
  }
  if (isStartupFileModalPreviousKey(msg)) {
    return [
      moveStartupFileModalSelection(model, -STARTUP_FILE_MODAL_SELECTION_STEP),
      []
    ];
  }
  if (isStartupFileModalAcceptKey(msg)) {
    return acceptStartupFileModalSelection(model, context.deps);
  }
  return [model, []];
}
function acceptStartupFileModalSelection(model, deps) {
  const row = startupFileModalSelectedRow(model);
  if (row == null) {
    return [model, []];
  }
  const [opened, commands] = openWorkspaceFileEntry(
    model,
    row.entry,
    () => model.time,
    deps
  );
  return row.entry.kind === FileEntryKinds.File ? [closeStartupFileModal(opened), commands] : [opened, commands];
}
function isStartupIntroSkipKey(msg) {
  return !msg.ctrl && !msg.alt && (msg.key === WorkspaceKeys.Enter || msg.key === WorkspaceKeys.Return || msg.key === WorkspaceKeys.Tab);
}
function isStartupFileModalReopenKey(msg) {
  return !msg.ctrl && !msg.alt && (msg.key === WorkspaceKeys.Enter || msg.key === WorkspaceKeys.Return || msg.key === WorkspaceKeys.Tab || msg.key === WorkspaceKeys.O);
}
function isStartupFileModalAcceptKey(msg) {
  return !msg.ctrl && !msg.alt && (msg.key === WorkspaceKeys.Enter || msg.key === WorkspaceKeys.Return);
}
function isStartupFileModalNextKey(msg) {
  return !msg.ctrl && !msg.alt && (msg.key === WorkspaceKeys.ArrowDown || msg.key === WorkspaceKeys.J);
}
function isStartupFileModalPreviousKey(msg) {
  return !msg.ctrl && !msg.alt && (msg.key === WorkspaceKeys.ArrowUp || msg.key === WorkspaceKeys.K);
}

// src/app/workspace/title-screen-key-bindings.ts
function updateTitleScreenKey(msg, model) {
  if (model.editor != null || workspaceDrawerHasFocus(model)) {
    return void 0;
  }
  return msg.key === WorkspaceKeys.Escape ? [{ ...model, quitConfirmOpen: true }, []] : void 0;
}

// src/app/workspace/file-search-input-key.ts
var KEYS = Object.freeze({
  Left: "left",
  Right: "right",
  Home: "home",
  End: "end",
  Backspace: "backspace",
  Delete: "delete",
  Space: "space",
  Clear: "u",
  Filter: "/",
  Escape: "escape",
  Enter: "enter"
});
var LITERAL_SPACE = " ";
var SINGLE_KEY_LENGTH = 1;
var NON_PRINTABLE = /[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}]/u;
var FORWARD_STEP = 1;
var BACKWARD_STEP = -1;
var EDITS = /* @__PURE__ */ new Map([
  [KEYS.Left, (state) => moveCursor(state, BACKWARD_STEP)],
  [KEYS.Right, (state) => moveCursor(state, FORWARD_STEP)],
  [KEYS.Home, (state) => ({ ...state, cursorIndex: 0 })],
  [KEYS.End, (state) => ({ ...state, cursorIndex: Array.from(state.input).length })],
  [KEYS.Backspace, deleteBeforeCursor],
  [KEYS.Delete, deleteAtCursor]
]);
function updateFileSearchInputKey(msg, model) {
  if (!fileExplorerHasFocus(model)) return void 0;
  const mode = updateFilterMode(msg, model);
  if (mode != null) return mode;
  if (!fileSearchHasFocus(model)) return void 0;
  const state = fileSearchState(model);
  const next = editFromKey(msg, state);
  if (next == null) return void 0;
  if (next.input !== state.input) return [fileSearchWithInput(model, next), []];
  return [next.cursorIndex === state.cursorIndex ? model : { ...model, fileSearch: next }, []];
}
function editFromKey(msg, state) {
  if (isClearKey(msg)) return EMPTY_FILE_SEARCH;
  if (msg.ctrl || msg.alt) return void 0;
  const edit = EDITS.get(msg.key);
  if (edit != null) return edit(state);
  const input = printableInput(msg);
  return input == null ? void 0 : insertAtCursor(state, input);
}
function isClearKey(msg) {
  return msg.ctrl === true && !msg.alt && msg.key === KEYS.Clear;
}
function printableInput(msg) {
  const value = msg.key === KEYS.Space ? LITERAL_SPACE : msg.key;
  return Array.from(value).length === SINGLE_KEY_LENGTH && !NON_PRINTABLE.test(value) ? msg.shift ? value.toUpperCase() : value : void 0;
}
function moveCursor(state, delta) {
  return { ...state, cursorIndex: Math.max(0, Math.min(Array.from(state.input).length, state.cursorIndex + delta)) };
}
function insertAtCursor(state, input) {
  const characters = Array.from(state.input);
  characters.splice(state.cursorIndex, 0, ...Array.from(input));
  return { input: characters.join(""), cursorIndex: state.cursorIndex + Array.from(input).length };
}
function deleteBeforeCursor(state) {
  if (state.cursorIndex <= 0) return state;
  const characters = Array.from(state.input);
  characters.splice(state.cursorIndex - FORWARD_STEP, FORWARD_STEP);
  return { input: characters.join(""), cursorIndex: state.cursorIndex - FORWARD_STEP };
}
function deleteAtCursor(state) {
  const characters = Array.from(state.input);
  characters.splice(state.cursorIndex, FORWARD_STEP);
  return { input: characters.join(""), cursorIndex: state.cursorIndex };
}
function updateFilterMode(msg, model) {
  if (msg.ctrl || msg.alt) return void 0;
  if (!model.fileSearchEditing) {
    return msg.key === KEYS.Filter ? [{ ...model, fileSearchEditing: true }, []] : void 0;
  }
  return msg.key === KEYS.Escape || msg.key === KEYS.Enter ? [{ ...model, fileSearchEditing: false }, []] : void 0;
}

// src/app/workspace/key-bindings.ts
function updateFromKey(msg, model, context) {
  const result = updatePriorityKey(msg, model, context) ?? updateFileSearchInputKey(msg, model) ?? updateHardGlobalWorkspaceKey(msg, model) ?? updateWorkspaceOverlayKey(msg, model, context) ?? updateGlobalWorkspaceKey(msg, model, context) ?? updateFocusedPaneKey(msg, model, context);
  return [
    clearWorkspaceInlinePanelAfterKey(msg, result[0]),
    result[1]
  ];
}
function updatePriorityKey(msg, model, context) {
  return updateQuitConfirmationKey(msg, model) ?? updateForceQuitWorkspaceKey(msg, model) ?? (model.settingsOpen && model.leaderCaptureActive ? updateSettingsKey(msg, model, context) : void 0);
}
function updateWorkspaceOverlayKey(msg, model, context) {
  return updateStartupFileModalKey(msg, model, context) ?? updateSettingsKey(msg, model, context) ?? updateCommandLineKey(msg, model, context) ?? updateTitleScreenKey(msg, model);
}

// src/app/workspace/file-explorer-pointer.ts
var MOUSE_PRESS = "press";
var MOUSE_MOVE = "move";
var MOUSE_BUTTON_LEFT = "left";
function updateFileExplorerPointer(msg, model, context) {
  const hover = updateFileDrawerHover(msg, model);
  if (hover != null) return [hover, []];
  const input = updateFooterFilterFromClick(msg, model) ?? updateFileSearchFromClick(msg, model);
  if (input != null) return [input, []];
  const clicked = updateFileDrawerFromClick(msg, model);
  if (clicked == null) return void 0;
  return context == null ? [clicked, []] : toggleFileTreeDirectory(clicked, context);
}
function updateFileDrawerFromClick(msg, model) {
  if (msg.action !== MOUSE_PRESS || msg.button !== MOUSE_BUTTON_LEFT) {
    return void 0;
  }
  const index = fileDrawerEntryIndexAt(msg, model);
  return index == null ? void 0 : { ...model, focusPane: FocusPanes.Files, selectedIndex: index, fileSearchEditing: false };
}
function fileDrawerEntryIndexAt(msg, model) {
  if (!fileDrawerPointerEnabled(model)) {
    return void 0;
  }
  const drawer2 = resolveWorkspaceLayout(
    model.columns,
    model.fileDrawerProgress,
    model.graftDrawerProgress
  ).fileDrawer;
  const withinDrawer = drawer2.width > 0 && msg.col >= drawer2.x + DRAWER_INNER_PAD && msg.col < drawer2.x + drawer2.width - DRAWER_INNER_PAD;
  if (!withinDrawer) {
    return void 0;
  }
  const row = msg.row - WORKSPACE_BODY_TOP_OFFSET - FILE_SEARCH_LIST_TOP;
  const listHeight = fileSearchListHeight(workspaceBodyHeight(model));
  if (row < 0 || row >= listHeight) {
    return void 0;
  }
  const entries = fileSearchEntries(model);
  const position = entries.findIndex(({ index: index2 }) => index2 === model.selectedIndex);
  const index = row + listScrollOffset(
    position,
    entries.length,
    listHeight
  );
  return entries[index]?.index;
}
function updateFileDrawerHover(msg, model) {
  if (msg.action !== MOUSE_MOVE) return void 0;
  const index = fileDrawerEntryIndexAt(msg, model);
  return model.fileHoveredIndex === index ? model : { ...model, fileHoveredIndex: index };
}
function fileDrawerPointerEnabled(model) {
  return model.fileDrawerOpen && !model.settingsOpen && !model.quitConfirmOpen && !model.startupFileModalOpen && !model.commandLine?.active;
}
function updateFileSearchFromClick(msg, model) {
  if (msg.action !== MOUSE_PRESS || msg.button !== MOUSE_BUTTON_LEFT || !fileDrawerPointerEnabled(model)) return void 0;
  if (msg.row !== WORKSPACE_BODY_TOP_OFFSET + FILE_SEARCH_ROW) return void 0;
  if (fileSearchState(model).input.length === 0) return void 0;
  const layout = resolveWorkspaceLayout(model.columns, model.fileDrawerProgress, model.graftDrawerProgress).fileDrawer;
  if (msg.col <= layout.x || msg.col >= layout.x + layout.width - DRAWER_INNER_PAD) return void 0;
  return { ...model, focusPane: FocusPanes.Files, fileSearchEditing: true };
}
function updateFooterFilterFromClick(msg, model) {
  if (!model.fileSearchEditing || !fileDrawerPointerEnabled(model)) return void 0;
  if (msg.action !== MOUSE_PRESS || msg.button !== MOUSE_BUTTON_LEFT || msg.row !== model.rows - workspaceFooterRows(model)) return void 0;
  const width = fileFilterPromptWidth(model);
  const column = msg.col - fileFilterPromptX(model);
  if (column < 0 || column >= width) return void 0;
  return { ...model, fileSearch: {
    ...fileSearchState(model),
    cursorIndex: fileSearchCursorAtColumn(fileSearchInputOptions(model, width), column)
  } };
}

// src/app/workspace/mouse.ts
function updateFromMouse(msg, model, sourceHighlighter, directoryContext) {
  const pointer = updateFileExplorerPointer(msg, model, directoryContext);
  if (pointer != null) return pointer;
  const deltaRows = mouseScrollDeltaRows(msg);
  if (deltaRows === 0) {
    return [model, []];
  }
  const drawer2 = updateScrollableDrawerFromMouse(model, deltaRows);
  if (drawer2 != null) {
    return [drawer2, []];
  }
  return updateEditorFromMouse(model, deltaRows, sourceHighlighter);
}
function updateScrollableDrawerFromMouse(model, deltaRows) {
  if (model.settingsOpen) {
    if (model.leaderCaptureActive) return model;
    return {
      ...model,
      settingsFocusIndex: moveSettingsFocusIndex(model.settingsFocusIndex, deltaRows, settingsRows(model).length)
    };
  }
  if (model.focusPane === FocusPanes.Files && model.fileDrawerOpen) {
    return scrollFileSearchSelection(model, deltaRows);
  }
  if (model.focusPane === FocusPanes.Graft && model.graftDrawerOpen) {
    return {
      ...model,
      graftSelectedIndex: scrollIndexByRows(model.graftSelectedIndex, graftOutlineLength(model), deltaRows)
    };
  }
  return void 0;
}
function updateEditorFromMouse(model, deltaRows, sourceHighlighter) {
  if (model.editor == null) {
    return [model, []];
  }
  const viewport2 = editorViewport(model);
  const editor = scrollTextViewport(model.editor, deltaRows, viewport2.height);
  const next = { ...model, editor };
  return model.viewMode === ViewModes.Source ? beginWorkspaceSourceHighlightRefresh(next, viewport2, sourceHighlighter) : [next, []];
}
function graftOutlineLength(model) {
  return model.graftInfo?.outlineItems.length ?? 0;
}

// src/app/raytracer-profiler.ts
var PROFILER_MESSAGE_STARTED = "profiler-started";
var PROFILER_MESSAGE_STOPPED = "profiler-stopped";
var PROFILER_EFFECT_RUNTIME_ISSUE = "runtime-issue";
var ProfilerMessageTypes = Object.freeze({
  Started: PROFILER_MESSAGE_STARTED,
  Stopped: PROFILER_MESSAGE_STOPPED
});
function createInitialProfilerState() {
  return { active: false };
}
function reduceProfilerMsg(state, msg) {
  if (msg.type === ProfilerMessageTypes.Started) {
    return { active: true, filePath: msg.filePath, fileHandle: msg.fileHandle };
  }
  if (msg.type === ProfilerMessageTypes.Stopped) {
    return { active: false };
  }
  return state;
}
function toggleProfiler(state, workspaceRoot, profiler) {
  if (state.active && state.fileHandle != null) {
    const nextState = { ...state, active: false };
    return [nextState, [endProfilerTraceCmd(state.fileHandle, profiler)]];
  }
  return [state, [startProfilerTraceCmd(workspaceRoot, profiler)]];
}
function endProfilerTraceCmd(activeHandle, profiler) {
  return async () => {
    try {
      await profiler.endTrace(activeHandle);
      return runtimeIssueEffect(`Profile trace saved to ${activeHandle.filePath}`, RuntimeIssueLevels.Warning, profiler);
    } catch (err) {
      return runtimeIssueEffect(`Failed to close profile: ${String(err)}`, RuntimeIssueLevels.Error, profiler);
    }
  };
}
function startProfilerTraceCmd(workspaceRoot, profiler) {
  return async () => {
    try {
      const fileHandle = await profiler.beginTrace(workspaceRoot);
      return { type: ProfilerMessageTypes.Started, filePath: fileHandle.filePath, fileHandle };
    } catch (err) {
      return runtimeIssueEffect(`Failed to start profile: ${String(err)}`, RuntimeIssueLevels.Error, profiler);
    }
  };
}
function runtimeIssueEffect(message2, level, profiler) {
  return {
    type: PROFILER_EFFECT_RUNTIME_ISSUE,
    issue: {
      message: message2,
      level,
      source: RuntimeIssueSources.Command,
      atMs: profiler.nowMs()
    }
  };
}
function streamProfilerFrame(state, frame, profiler) {
  if (!state.active || state.fileHandle == null) {
    return void 0;
  }
  const activeHandle = state.fileHandle;
  return async () => {
    try {
      await profiler.appendTraceFrame(activeHandle, frame);
      return void 0;
    } catch (err) {
      return {
        type: PROFILER_EFFECT_RUNTIME_ISSUE,
        issue: {
          message: `Failed to stream profile: ${String(err)}`,
          level: RuntimeIssueLevels.Error,
          source: RuntimeIssueSources.Command,
          atMs: profiler.nowMs()
        }
      };
    }
  };
}

// src/app/workspace/runtime-state.ts
var UnsupportedDrawerKindError = class extends Error {
  constructor(kind) {
    super(`unsupported drawer kind: ${String(kind)}`);
    this.name = "UnsupportedDrawerKindError";
  }
};
function applyDrawerProgress(model, kind, value) {
  switch (kind) {
    case DrawerKinds.Files:
      return { ...model, fileDrawerProgress: clamp012(value) };
    case DrawerKinds.Graft:
      return { ...model, graftDrawerProgress: clamp012(value) };
  }
  return unreachableDrawerKind(kind);
}
function applyStartupFileDrawerProgress(model, value) {
  return { ...model, startupFileDrawerProgress: clamp012(value) };
}
function unreachableDrawerKind(kind) {
  throw new UnsupportedDrawerKindError(kind);
}
function applyGraftInfo(model, info) {
  return {
    ...model,
    graftInfo: info,
    graftLoading: false,
    graftSelectedIndex: clampIndex(model.graftSelectedIndex, info.outlineItems.length),
    expandedProjectionLaneIndex: refreshedProjectionLaneIndex(info, model.expandedProjectionLaneIndex)
  };
}
function refreshedProjectionLaneIndex(info, currentIndex) {
  if (currentIndex == null) {
    return void 0;
  }
  return graftProjectionPanelLanes(info)[currentIndex]?.reviewPayload == null ? void 0 : currentIndex;
}

// src/app/workspace/workspace-text-result-guards.ts
var DEPENDENT_EDIT_BLOCKED_PREFIX = "Text edit blocked by obstructed intent";
var ISSUE_LEVEL_ERROR2 = "error";
var ISSUE_SOURCE_COMMAND2 = "command";
function shouldIgnoreTextEditObstruction(authority, requestId, latestRequestId) {
  if (requestId > latestRequestId) {
    return true;
  }
  if (requestId === latestRequestId) {
    return false;
  }
  return !hasPredictedDependentEdit(authority, requestId);
}
function textEditResultBlockedByEarlierObstruction(authority, requestId) {
  return authority.blockedByClientSeq != null && requestId > authority.blockedByClientSeq;
}
function shouldRecordIntermediateTextEditResult(authority, requestId, latestRequestId) {
  return requestId < latestRequestId && hasPredictedDependentEdit(authority, requestId);
}
function dependentEditBlockedIssue(filePath, blockedByClientSeq, atMs) {
  const blocker = blockedByClientSeq == null ? "request:unknown" : `request:${blockedByClientSeq}`;
  return {
    message: `${DEPENDENT_EDIT_BLOCKED_PREFIX}: ${filePath}: ${blocker}`,
    level: ISSUE_LEVEL_ERROR2,
    source: ISSUE_SOURCE_COMMAND2,
    atMs
  };
}
function textEditResultTargetsAuthority(authority, result) {
  return isOpenedAuthority(authority) && (result.kind === WorkspaceTextResultKinds.Obstructed ? result.filePath === authority.filePath : textResultBufferMatchesAuthority(authority, result));
}
function textCheckpointResultTargetsAuthority(authority, result) {
  return isOpenedAuthority(authority) && (result.kind === WorkspaceTextResultKinds.Obstructed ? result.filePath === authority.filePath : textResultBufferMatchesAuthority(authority, result));
}
function textExportResultTargetsAuthority(authority, result) {
  return isOpenedAuthority(authority) && (result.kind === WorkspaceTextResultKinds.Obstructed ? result.filePath === authority.filePath : textResultBufferMatchesAuthority(authority, result));
}
function textReadResultTargetsAuthority(authority, result) {
  return isOpenedAuthority(authority) && (result.kind === WorkspaceTextResultKinds.Obstructed ? result.filePath === authority.filePath : textResultBufferMatchesAuthority(authority, result));
}
function hasPredictedDependentEdit(authority, requestId) {
  return authority.pendingClientSeq != null && requestId <= authority.pendingClientSeq && (authority.pendingIntentStatus === WorkspaceTextIntentStatuses.Predicted || authority.pendingIntentStatus === WorkspaceTextIntentStatuses.Submitted);
}
function isOpenedAuthority(authority) {
  return authority.kind === WorkspaceTextAuthorityKinds.Opened;
}
function textResultBufferMatchesAuthority(authority, result) {
  return result.filePath === authority.filePath && result.bufferId === authority.bufferId;
}

// src/app/workspace/workspace-text-runtime-state.ts
var FOCUS_PANE_EDITOR = "editor";
function applyWorkspaceTextMessage(deps, msg, model) {
  if (msg.type === WorkspaceMessageTypes.TextOpenResult) {
    return applyTextOpenResult(deps, msg, model);
  }
  if (msg.type === WorkspaceMessageTypes.TextEditResult) {
    return applyTextEditResult(deps, msg, model);
  }
  if (msg.type === WorkspaceMessageTypes.TextCheckpointResult) {
    return applyTextCheckpointResult(deps, msg, model);
  }
  if (msg.type === WorkspaceMessageTypes.TextExportResult) {
    return applyTextExportResult(deps, msg, model);
  }
  return msg.type === WorkspaceMessageTypes.TextReadResult ? applyTextReadResult(deps, msg, model) : void 0;
}
function applyTextOpenResult(deps, msg, model) {
  if (model.textAuthority.kind !== WorkspaceTextAuthorityKinds.PendingOpen || model.textAuthority.requestId !== msg.requestId) {
    return [model, []];
  }
  if (msg.result.kind === WorkspaceTextResultKinds.Obstructed) {
    const obstructed = {
      ...model,
      textAuthority: obstructedTextAuthority(model, msg.result.filePath, msg.requestId, msg.result.issue)
    };
    return pushRuntimeIssueToast(obstructed, msg.result.issue, deps.createNotificationTickCmd);
  }
  return refreshAfterOpen(deps, openedTextModel(model, msg.result));
}
function obstructedTextAuthority(model, filePath, requestId, issue) {
  return obstructedWorkspaceTextAuthority(
    model.textRuntimeProfile,
    filePath,
    requestId,
    issue
  );
}
function openedTextModel(model, result) {
  const textAuthority = openedWorkspaceTextAuthority({
    profile: model.textRuntimeProfile,
    filePath: result.filePath,
    bufferId: result.bufferId,
    readOnly: result.readOnly,
    dirty: false,
    materialization: result.materialization,
    hostBasis: result.hostBasis,
    hostAbsenceBasisHeadId: result.hostBasis === WorkspaceTextHostBasisKinds.Missing ? result.importHeadId : void 0,
    hostFingerprint: result.hostFingerprint,
    importHeadId: result.importHeadId,
    cache: result.cache
  });
  return {
    ...model,
    textAuthority,
    editor: editorFromWorkspaceTextLines({
      filePath: result.filePath,
      readOnly: result.readOnly,
      dirty: textAuthority.dirty,
      lines: result.initialLines,
      existing: model.editor
    }),
    viewMode: ViewModes.Source,
    focusPane: FOCUS_PANE_EDITOR,
    fileSearchEditing: false,
    graftInfo: void 0,
    graftLoading: false,
    graftSelectedIndex: 0
  };
}
function applyTextEditResult(deps, msg, model) {
  const authority = model.textAuthority;
  if (authority.kind !== WorkspaceTextAuthorityKinds.Opened) {
    return [model, []];
  }
  if (!textEditResultTargetsAuthority(authority, msg.result)) {
    return [model, []];
  }
  if (msg.result.kind === WorkspaceTextResultKinds.Obstructed) {
    return shouldIgnoreTextEditObstruction(authority, msg.requestId, model.textRequestId) ? [model, []] : applyTextEditObstruction(deps, msg, model, authority);
  }
  if (msg.requestId !== model.textRequestId) {
    return shouldRecordIntermediateTextEditResult(authority, msg.requestId, model.textRequestId) ? applyIntermediateTextEditResult(deps, msg, model, authority) : [model, []];
  }
  if (textEditResultBlockedByEarlierObstruction(authority, msg.requestId)) {
    return applyBlockedDependentTextEdit(deps, msg, model, authority);
  }
  return applyAppliedTextEditResult(deps, msg, model, authority);
}
function applyIntermediateTextEditResult(deps, msg, model, authority) {
  if (msg.result.kind !== WorkspaceTextResultKinds.Applied) {
    return [model, []];
  }
  const withCache = workspaceTextAuthorityWithCache(
    textAuthorityWithIntermediateEditReceipt(authority, msg.requestId, msg.result),
    msg.result.cache
  );
  const withCurrentObservation = workspaceTextAuthorityWithCurrentJeditCommandObservation(withCache);
  const applied = {
    ...model,
    inlinePanel: void 0,
    textAuthority: withCurrentObservation
  };
  return refreshAfterEdit(deps, applied);
}
function textAuthorityWithIntermediateEditReceipt(authority, requestId, result) {
  if (requestId === authority.pendingClientSeq) {
    return workspaceTextAuthorityWithAppliedJeditCommandReceipt(
      authority,
      requestId,
      result.receiptId,
      void 0,
      { causalTransition: result.causalTransition, lineChanges: result.lineChanges }
    );
  }
  const event = receivedJeditCommandEventForRequest(authority, requestId, result.receiptId);
  return {
    ...authority,
    pendingReceiptId: result.receiptId,
    lastReceiptId: result.receiptId,
    lastCommandEvent: event ?? authority.lastCommandEvent
  };
}
function applyAppliedTextEditResult(deps, msg, model, authority) {
  if (msg.result.kind !== WorkspaceTextResultKinds.Applied) {
    return [model, []];
  }
  const withCache = workspaceTextAuthorityWithCache(
    workspaceTextAuthorityWithAppliedJeditCommandReceipt(
      authority,
      msg.requestId,
      msg.result.receiptId,
      void 0,
      { causalTransition: msg.result.causalTransition, lineChanges: msg.result.lineChanges }
    ),
    msg.result.cache
  );
  const withCurrentObservation = workspaceTextAuthorityWithCurrentJeditCommandObservation(withCache);
  const applied = {
    ...model,
    inlinePanel: void 0,
    textAuthority: withCurrentObservation,
    editor: editorAfterTextEdit(model, withCurrentObservation, msg.result.cursorAfter)
  };
  return refreshAfterEdit(deps, applied);
}
function applyTextEditObstruction(deps, msg, model, authority) {
  if (msg.result.kind !== WorkspaceTextResultKinds.Obstructed) {
    return [model, []];
  }
  const obstructed = {
    ...model,
    textAuthority: workspaceTextAuthorityWithObstruction(authority, msg.requestId, msg.result.issue)
  };
  return pushRuntimeIssueToast(
    obstructed,
    msg.result.issue,
    deps.createNotificationTickCmd
  );
}
function applyBlockedDependentTextEdit(deps, msg, model, authority) {
  if (msg.result.kind !== WorkspaceTextResultKinds.Applied) {
    return [model, []];
  }
  const issue = dependentEditBlockedIssue(msg.result.filePath, authority.blockedByClientSeq, deps.nowMs());
  const blocked = {
    ...model,
    textAuthority: workspaceTextAuthorityWithBlockedIntent(authority)
  };
  return pushRuntimeIssueToast(
    blocked,
    issue,
    deps.createNotificationTickCmd
  );
}
function editorAfterTextEdit(model, authority, cursorAfter) {
  const editor = workspaceModelWithTextAuthorityEditor(model, authority).editor;
  if (editor == null || cursorAfter == null) {
    return editor;
  }
  const viewport2 = editorViewport(model);
  return ensureEditorVisible({
    ...editor,
    cursorRow: cursorAfter.row,
    cursorCol: cursorAfter.column
  }, viewport2.width, viewport2.height);
}
function applyTextCheckpointResult(deps, msg, model) {
  const authority = model.textAuthority;
  if (authority.kind !== WorkspaceTextAuthorityKinds.Opened || msg.requestId !== model.textRequestId || !textCheckpointResultTargetsAuthority(authority, msg.result)) {
    return [model, []];
  }
  if (msg.result.kind === WorkspaceTextResultKinds.Obstructed) {
    return pushRuntimeIssueToast(
      model,
      msg.result.issue,
      deps.createNotificationTickCmd
    );
  }
  const textAuthority = workspaceTextAuthorityWithCheckpoint(
    authority,
    msg.result.checkpointId,
    msg.result.basisHeadId
  );
  return [withTextAuthority(model, textAuthority), []];
}
function applyTextExportResult(deps, msg, model) {
  const authority = model.textAuthority;
  if (authority.kind !== WorkspaceTextAuthorityKinds.Opened || msg.requestId !== model.textRequestId || !textExportResultTargetsAuthority(authority, msg.result)) {
    return [model, []];
  }
  if (msg.result.kind === WorkspaceTextResultKinds.Obstructed) {
    const obstructed = { ...model, quitAfterSaveRequestId: void 0 };
    return pushRuntimeIssueToast(obstructed, msg.result.issue, deps.createNotificationTickCmd);
  }
  const textAuthority = workspaceTextAuthorityWithExport(
    authority,
    msg.result.readingId,
    msg.result.basisHeadId,
    msg.result.hostFingerprint
  );
  const exported = withTextAuthority({
    ...model,
    quitAfterSaveRequestId: void 0,
    quitConfirmOpen: shouldOpenQuitAfterExport(model, msg.requestId)
  }, textAuthority);
  const checkpoint = createWorkspaceTextCheckpointCmd({
    requestId: msg.requestId,
    filePath: msg.result.filePath,
    bufferId: msg.result.bufferId,
    basisHeadId: msg.result.basisHeadId,
    productionTextSession: deps.productionTextSession,
    atMs: deps.nowMs()
  });
  return [exported, [checkpoint]];
}
function applyTextReadResult(deps, msg, model) {
  const authority = model.textAuthority;
  if (authority.kind !== WorkspaceTextAuthorityKinds.Opened || msg.requestId !== model.textRequestId || !textReadResultTargetsAuthority(authority, msg.result)) {
    return [model, []];
  }
  if (msg.result.kind === WorkspaceTextResultKinds.Obstructed) {
    return pushRuntimeIssueToast(
      model,
      msg.result.issue,
      deps.createNotificationTickCmd
    );
  }
  return [withTextAuthority(model, workspaceTextAuthorityWithCache(authority, msg.result.cache)), []];
}
function refreshAfterOpen(deps, model) {
  return beginEditorProjectionRefresh(model, { refreshGraft: model.graftDrawerOpen }, deps);
}
function refreshAfterEdit(deps, model) {
  return beginEditorSourceHighlightRefresh(model, deps);
}
function withTextAuthority(model, textAuthority) {
  return workspaceModelWithTextAuthorityEditor(model, textAuthority);
}
function shouldOpenQuitAfterExport(model, requestId) {
  return model.quitConfirmOpen || model.quitAfterSaveRequestId === requestId;
}

// src/app/workspace/workspace-text-message-reducer.ts
function applyWorkspaceTextMessage2(deps, msg, model) {
  const result = applyWorkspaceTextMessage(deps, msg, model);
  if (result == null || !messageMayMoveCausalLineBasis(msg)) {
    return result;
  }
  const [next, commands] = result;
  const [refreshed, causalCommands] = ensureWorkspaceCausalLineChangeRefresh(
    next,
    deps.productionTextSession
  );
  return [refreshed, [...causalCommands, ...commands]];
}
function messageMayMoveCausalLineBasis(msg) {
  return msg.type === WorkspaceMessageTypes.TextEditResult || msg.type === WorkspaceMessageTypes.TextExportResult;
}

// src/app/workspace/runtime.ts
var FRAME_TIME_HISTORY_SIZE = 50;
var createWorkspaceRuntime = (deps) => {
  const renderWorkspace = createWorkspaceRenderer();
  return {
    init: () => {
      const model = {
        ...createInitialModel(
          deps.initialWorkingDirectory,
          deps.initialColumns,
          deps.initialRows,
          {
            ...deps.initialModel,
            nowMs: deps.initialModel.nowMs ?? deps.nowMs()
          }
        ),
        profiler: createInitialProfilerState(),
        ...initialLeaderSettings(deps)
      };
      return [model, initialRuntimeCommands(deps, model)];
    },
    update: (msg, model) => updateWorkspaceRuntime(deps, msg, model),
    view: (model) => renderWorkspace(model),
    routeRuntimeIssue: (issue) => ({
      type: WorkspaceMessageTypes.RuntimeIssue,
      issue
    })
  };
};
function updateWorkspaceRuntime(deps, msg, model) {
  return synchronizeFileExplorerPreview(syncWorkspaceRuntimeResult(
    rebaseFrameClock(deps, model, updateWorkspaceRuntimeState(deps, msg, model))
  ), deps.filePreviewSource, deps.previewHighlighter);
}
function rebaseFrameClock(deps, previous, result) {
  const [next, commands] = result;
  if (workspaceAnimationIsActive(previous) || !workspaceAnimationIsActive(next)) {
    return result;
  }
  return [{ ...next, lastFrameMs: deps.nowMs() }, commands];
}
function updateWorkspaceRuntimeState(deps, msg, model) {
  const resized = updateResizeMessage(deps, msg, model);
  if (resized != null) {
    return resized;
  }
  const state = updateWorkspaceStateMessage(deps, msg, model);
  if (state != null) {
    return state;
  }
  const effects = updateWorkspaceEffectMessage(deps, msg, model);
  if (effects != null) {
    return effects;
  }
  return updateWorkspaceInputMessage(deps, msg, model);
}
function syncWorkspaceRuntimeResult(result) {
  return [syncActiveWorkspaceBufferRecord(result[0]), result[1]];
}
function initialRuntimeCommands(deps, model) {
  return [...startupProfilerCommands(deps, model), deps.createTimeTickCmd()];
}
function startupProfilerCommands(deps, model) {
  if (!deps.profileOnStartup) {
    return [];
  }
  const [, commands] = toggleProfiler(
    model.profiler,
    model.workspaceRoot,
    deps.profiler
  );
  return commands;
}
function updateResizeMessage(deps, msg, model) {
  if (msg.type !== WorkspaceInputMessageTypes.Resize) {
    return void 0;
  }
  const resized = resizeWorkspaceModel(model, msg);
  return applyNotificationState(
    resized,
    resized.notifications,
    deps.nowMs(),
    deps.createNotificationTickCmd
  );
}
function resizeWorkspaceModel(model, msg) {
  const viewport2 = editorViewport({
    ...model,
    columns: msg.columns,
    rows: msg.rows
  });
  return {
    ...model,
    columns: msg.columns,
    rows: msg.rows,
    editor: model.editor == null ? void 0 : ensureEditorVisible(model.editor, viewport2.width, viewport2.height)
  };
}
function updateWorkspaceStateMessage(deps, msg, model) {
  if (msg.type === WorkspaceMessageTypes.FileExplorerPreviewResult) return [applyFileExplorerPreview(model, msg), []];
  const animation = updateAnimationStateMessage(msg, model);
  if (animation != null) {
    return animation;
  }
  if (msg.type === WorkspaceMessageTypes.GraftInfo) {
    return updateGraftInfoMessage(msg, model);
  }
  if (msg.type === WorkspaceMessageTypes.GraftDiagnostics) {
    return [applyGraftDiagnostics(model, msg.requestId, msg.report), []];
  }
  const generated = updateGeneratedStateMessage(msg, model);
  if (generated != null) {
    return generated;
  }
  const text = isWorkspaceMsg(msg) ? applyWorkspaceTextMessage2(deps, msg, model) : void 0;
  if (text != null) {
    return text;
  }
  return void 0;
}
function updateGeneratedStateMessage(msg, model) {
  if (msg.type === WorkspaceMessageTypes.CausalLineChangesResult) {
    return applyWorkspaceCausalLineChangeResult(msg, model);
  }
  if (msg.type === SOURCE_HIGHLIGHT_MESSAGE) {
    return [reduceSourceHighlightMsg(model, msg), []];
  }
  return msg.type === WorkspaceMessageTypes.CommandLineFilePreviewResult ? [applyWorkspaceCommandLineFilePreviewResult(model, msg), []] : void 0;
}
function updateAnimationStateMessage(msg, model) {
  if (msg.type === WorkspaceMessageTypes.DrawerProgress) {
    return [applyDrawerProgress(model, msg.kind, msg.value), []];
  }
  return msg.type === WorkspaceMessageTypes.StartupFileDrawerProgress ? [applyStartupFileDrawerProgress(model, msg.value), []] : void 0;
}
function updateGraftInfoMessage(msg, model) {
  return msg.requestId === model.graftRequestId ? [applyGraftInfo(model, msg.info), []] : [model, []];
}
function isWorkspaceMsg(msg) {
  return msg.type !== WorkspaceInputMessageTypes.Resize && msg.type !== WorkspaceInputMessageTypes.Key && msg.type !== WorkspaceInputMessageTypes.Mouse;
}
function updateWorkspaceEffectMessage(deps, msg, model) {
  if (msg.type === WorkspaceMessageTypes.WhyRangeResult) {
    return applyWorkspaceWhyRangeResult(msg, model);
  }
  if (msg.type === WorkspaceMessageTypes.NotificationTick) {
    return tickNotificationState(
      model,
      msg.atMs,
      deps.createNotificationTickCmd
    );
  }
  if (msg.type === WorkspaceMessageTypes.TimeTick) {
    return updateTimeTickMessage(deps, msg.time, model);
  }
  if (msg.type === WorkspaceMessageTypes.TogglePerf) {
    return [{ ...model, perfVisible: !model.perfVisible }, []];
  }
  return updateProfilerOrIssueMessage(deps, msg, model);
}
function updateTimeTickMessage(deps, time, model) {
  if (!workspaceAnimationIsActive(model)) {
    return [model, []];
  }
  const now = deps.nowMs();
  const frameTime = now - model.lastFrameMs;
  const nextModel = applyStartupIntroTime({
    ...model,
    time,
    lastFrameMs: now,
    frameTimeMs: frameTime,
    frameTimeHistory: [...model.frameTimeHistory, frameTime].slice(
      -FRAME_TIME_HISTORY_SIZE
    )
  });
  const startupDrawerCommands = startupFileDrawerIntroCommands(
    deps,
    model,
    nextModel
  );
  const profilerStream = activeProfilerStreamCommand(
    deps,
    time,
    frameTime,
    nextModel
  );
  return [
    nextModel,
    [
      ...startupDrawerCommands,
      ...profilerStream == null ? [] : [profilerStream]
    ]
  ];
}
function activeProfilerStreamCommand(deps, time, frameTime, model) {
  if (!model.profiler.active || model.profiler.fileHandle == null) {
    return void 0;
  }
  return streamProfilerFrame(
    model.profiler,
    {
      time,
      frameTimeMs: frameTime,
      columns: model.columns,
      rows: model.rows,
      memory: deps.profiler.memoryUsage()
    },
    deps.profiler
  );
}
function startupFileDrawerIntroCommands(deps, previous, next) {
  return !previous.startupFileModalOpen && next.startupFileModalOpen ? deps.createStartupFileDrawerAnimationCmd(
    previous.startupFileDrawerProgress,
    1
  ) : [];
}
function updateProfilerOrIssueMessage(deps, msg, model) {
  if (msg.type === WorkspaceMessageTypes.ToggleProfiler) {
    const [nextProfiler, commands] = toggleProfiler(
      model.profiler,
      model.workspaceRoot,
      deps.profiler
    );
    return [{ ...model, profiler: nextProfiler }, commands];
  }
  if (msg.type === WorkspaceMessageTypes.RuntimeIssue) {
    return pushRuntimeIssueToast(
      model,
      msg.issue,
      deps.createNotificationTickCmd
    );
  }
  return isProfilerMsg(msg) ? [{ ...model, profiler: reduceProfilerMsg(model.profiler, msg) }, []] : void 0;
}
function updateWorkspaceInputMessage(deps, msg, model) {
  if (msg.type === WorkspaceInputMessageTypes.Mouse) {
    return updateFromMouse(
      msg,
      model,
      deps.sourceHighlighter,
      { fileSystem: deps.fileSystem, nowMs: deps.nowMs }
    );
  }
  return msg.type === WorkspaceInputMessageTypes.Key ? updateFromKey(msg, model, workspaceKeyDeps(deps)) : [model, []];
}
function workspaceKeyDeps(deps) {
  return {
    nowMs: deps.nowMs,
    createDrawerAnimationCmd: deps.createDrawerAnimationCmd,
    createStartupFileDrawerAnimationCmd: deps.createStartupFileDrawerAnimationCmd,
    createNotificationTickCmd: deps.createNotificationTickCmd,
    deps: {
      footerPreferences: deps.footerPreferences,
      jimSettings: deps.jimSettings,
      fileSystem: deps.fileSystem,
      editorFile: deps.editorFile,
      sourceHighlighter: deps.sourceHighlighter,
      graftSession: deps.graftSession,
      graftDiagnostics: deps.graftDiagnostics,
      productionTextSession: deps.productionTextSession
    }
  };
}
function initialLeaderSettings(deps) {
  const saved = deps.jimSettings?.load();
  return saved == null ? {} : {
    leaderKey: saved.leaderKey,
    leaderSettingsIssue: saved.issue
  };
}
function isProfilerMsg(msg) {
  return msg.type === ProfilerMessageTypes.Started || msg.type === ProfilerMessageTypes.Stopped;
}

// src/adapters/web/web-filesystem.ts
var encoder = new TextEncoder();
function simpleDigest(text) {
  let hash = 2166136261;
  const bytes = encoder.encode(text);
  for (let i = 0; i < bytes.length; i += 1) {
    hash ^= bytes[i] ?? 0;
    hash = Math.imul(hash, 16777619);
  }
  return (hash >>> 0).toString(16).padStart(8, "0");
}
function resolveFsOptions(optionsOrOnSave) {
  if (typeof optionsOrOnSave === "function") {
    return { onSave: optionsOrOnSave, storagePrefix: "jim.web." };
  }
  return {
    storage: optionsOrOnSave?.storage,
    storagePrefix: optionsOrOnSave?.storagePrefix ?? "jim.web.",
    onSave: optionsOrOnSave?.onSave
  };
}
function seedVirtualFiles(initialFiles, opts) {
  const files = /* @__PURE__ */ new Map();
  const prefix = opts.storagePrefix ?? "jim.web.";
  for (const [rawPath, spec] of Object.entries(initialFiles)) {
    const norm = normalizePosix(rawPath);
    const persisted = !spec.readOnly && opts.storage ? opts.storage.getItem(`${prefix}${norm}`) : null;
    files.set(norm, { content: persisted ?? spec.content, readOnly: Boolean(spec.readOnly) });
  }
  return files;
}
function pushDirectoryEntry(out, dirs, dir, fullPath, rest) {
  const slash = rest.indexOf("/");
  if (slash < 0) {
    if (rest.length > 0) out.push({ kind: FileEntryKinds.File, name: rest, path: fullPath });
    return;
  }
  const subName = rest.slice(0, slash);
  if (dirs.has(subName)) return;
  dirs.add(subName);
  out.push({ kind: FileEntryKinds.Directory, name: subName, path: posixJoin(dir, subName) });
}
function collectDirectoryEntries(files, cwd) {
  const dir = normalizePosix(cwd);
  const prefix = dir === "/" ? "/" : `${dir}/`;
  const dirs = /* @__PURE__ */ new Set();
  const out = dir === "/" ? [] : [{ kind: FileEntryKinds.Parent, name: "..", path: posixDirname(dir) }];
  for (const fullPath of files.keys()) {
    if (fullPath.startsWith(prefix)) {
      pushDirectoryEntry(out, dirs, dir, fullPath, fullPath.slice(prefix.length));
    }
  }
  return out.sort((a, b) => a.name.localeCompare(b.name));
}
function createEditorFileAdapter(files, opts) {
  const prefix = opts.storagePrefix ?? "jim.web.";
  return {
    loadEditorFile(filePath) {
      const normalized = normalizePosix(filePath);
      const entry = files.get(normalized);
      if (!entry) return missingEditorFile(normalized);
      return {
        kind: EditorFileLoadKinds.File,
        lines: entry.content.split("\n"),
        readOnly: entry.readOnly,
        fingerprint: {
          algorithm: EditorFileFingerprintAlgorithms.Sha256,
          digest: simpleDigest(entry.content),
          byteLength: encoder.encode(entry.content).byteLength
        }
      };
    },
    saveEditorFile(filePath, lines) {
      const normalized = normalizePosix(filePath);
      if (files.get(normalized)?.readOnly) return;
      const content = lines.join("\n");
      files.set(normalized, { content, readOnly: false });
      try {
        opts.storage?.setItem(`${prefix}${normalized}`, content);
      } catch {
      }
      opts.onSave?.(normalized, content);
    }
  };
}
function createPreviewAdapter(files) {
  return {
    loadFilePreview(filePath) {
      const entry = files.get(normalizePosix(filePath));
      if (!entry) return { kind: FilePreviewKinds.Unavailable };
      const allLines = entry.content.split("\n");
      const truncated = allLines.length > FILE_PREVIEW_MAX_LINES;
      return {
        kind: FilePreviewKinds.Loaded,
        lines: truncated ? allLines.slice(0, FILE_PREVIEW_MAX_LINES) : allLines,
        truncated
      };
    }
  };
}
function createWebFileSystem(initialFiles, optionsOrOnSave) {
  const opts = resolveFsOptions(optionsOrOnSave);
  const files = seedVirtualFiles(initialFiles, opts);
  const fileSystem = {
    loadEntries: (cwd) => collectDirectoryEntries(files, cwd),
    describeDirectoryIssue: (_action, cwd, cause) => ({
      title: `Directory unavailable: ${posixBasename(cwd)}`,
      message: typeof cause === "string" ? cause : cause.message
    }),
    dirname: posixDirname,
    join: posixJoin,
    resolve: posixJoin
  };
  return {
    fileSystem,
    editorFile: createEditorFileAdapter(files, opts),
    filePreviewSource: createPreviewAdapter(files),
    setFile(filePath, content, options) {
      const normalized = normalizePosix(filePath);
      files.set(normalized, { content, readOnly: options?.readOnly ?? files.get(normalized)?.readOnly ?? false });
    },
    getFile: (filePath) => files.get(normalizePosix(filePath))
  };
}

// src/ports/echo-text-contract-host.ts
var EchoTextHostOutcomeKinds = Object.freeze({
  Opened: "opened",
  Applied: "applied",
  CheckpointDeclared: "checkpoint-declared",
  Observed: "observed",
  Obstructed: "obstructed"
});
var EchoTextHostRequestKinds = Object.freeze({
  Open: "open",
  Replace: "replace",
  DeclareCheckpoint: "declare-checkpoint",
  Observe: "observe"
});
var EchoTextHostOperationNames = Object.freeze({
  CreateBufferWorldline: "createBufferWorldline",
  ReplaceRangeAsTick: "replaceRangeAsTick",
  DeclareCheckpoint: "declareCheckpoint",
  TextWindow: "textWindow"
});
var EchoTextHostCheckpointReasons = Object.freeze({
  ManualSave: "manual-save",
  Autosave: "autosave",
  RetentionBoundary: "retention-boundary",
  Export: "export",
  Import: "import"
});
var EchoTextHostBasisKinds = Object.freeze({
  File: "file",
  Missing: "missing"
});
var EchoTextHostReopenObstructionCodes = Object.freeze({
  ImportAnchorMissing: "import-anchor-missing",
  FileChangedSinceImport: "file-changed-since-import",
  FileAndBufferChangedSinceImport: "file-and-buffer-changed-since-import"
});

// src/adapters/production-text-import-anchor.ts
var REOPEN_OBSTRUCTION_CODES = /* @__PURE__ */ new Map([
  [EchoTextHostReopenObstructionCodes.ImportAnchorMissing, ProductionTextObstructionCodes.ImportAnchorMissing],
  [EchoTextHostReopenObstructionCodes.FileChangedSinceImport, ProductionTextObstructionCodes.FileChangedSinceImport],
  [
    EchoTextHostReopenObstructionCodes.FileAndBufferChangedSinceImport,
    ProductionTextObstructionCodes.FileAndBufferChangedSinceImport
  ]
]);
function echoTextHostBasis(basis) {
  if (basis.kind === ProductionTextHostBasisKinds.Missing) {
    return { kind: EchoTextHostBasisKinds.Missing };
  }
  return {
    kind: EchoTextHostBasisKinds.File,
    sha256: basis.fingerprint.digest,
    byteLength: basis.fingerprint.byteLength
  };
}
function productionTextImportAnchor(anchor) {
  return { headId: anchor.headId, hostBasis: productionTextHostBasis(anchor.hostBasis) };
}
function productionTextHostBasis(basis) {
  if (basis.kind === EchoTextHostBasisKinds.Missing) {
    return { kind: ProductionTextHostBasisKinds.Missing };
  }
  return {
    kind: ProductionTextHostBasisKinds.File,
    fingerprint: {
      algorithm: EditorFileFingerprintAlgorithms.Sha256,
      digest: basis.sha256,
      byteLength: basis.byteLength
    }
  };
}
function sameEchoTextHostBasis(left, right) {
  if (left.kind === EchoTextHostBasisKinds.Missing || right.kind === EchoTextHostBasisKinds.Missing) {
    return left.kind === right.kind;
  }
  return left.sha256 === right.sha256 && left.byteLength === right.byteLength;
}
function openObstructionCode(hostCode) {
  return REOPEN_OBSTRUCTION_CODES.get(hostCode) ?? ProductionTextObstructionCodes.Open;
}

// src/adapters/workspace-production-text-session.ts
var UNSUPPORTED_CORRIDOR_MESSAGE = "The current generated Wesley compatibility corridor does not implement this operation. Edict migration will add it explicitly.";
var CHECKPOINT_REASONS = Object.freeze({
  [CheckpointKinds.ManualSave]: EchoTextHostCheckpointReasons.ManualSave,
  [CheckpointKinds.AutoSave]: EchoTextHostCheckpointReasons.Autosave
});
function createWorkspaceProductionTextSession(host) {
  return Object.freeze({
    openBuffer: (request) => openBuffer(host, request),
    insertText: (request) => insertText3(host, request),
    replaceRange: (request) => applyEdit(host, request),
    deleteRange: (request) => deleteRange(host, request),
    multiRangeEdit: (request) => unsupportedOperation(ProductionTextObstructionCodes.Edit, request),
    checkpointBuffer: (request) => declareCheckpoint(host, request),
    observeWindow: (request) => observeWindow(host, request),
    observeCausalLineDiff: (request) => unsupportedOperation(ProductionTextObstructionCodes.Query, request),
    exportSnapshot: (request) => unsupportedOperation(ProductionTextObstructionCodes.Export, request),
    explainRange: (request) => unsupportedOperation(ProductionTextObstructionCodes.WhyRange, request)
  });
}
function insertText3(host, request) {
  return applyEdit(host, {
    bufferId: request.bufferId,
    startByte: request.startByte,
    endByte: request.startByte,
    insertText: request.insertText,
    atMs: request.atMs
  });
}
function deleteRange(host, request) {
  return applyEdit(host, {
    ...request,
    insertText: ""
  });
}
async function openBuffer(host, request) {
  const hostBasis = echoTextHostBasis(request.hostBasis);
  const outcome = await host.openBuffer({
    bufferKey: request.bufferKey,
    initialText: request.initialText,
    projectionPath: request.projectionPath ?? null,
    hostBasis
  });
  if (outcome.kind === EchoTextHostOutcomeKinds.Obstructed) {
    return createProductionTextObstruction(openObstructionCode(outcome.code), request.atMs, outcome.message);
  }
  if (!sameEchoTextHostBasis(outcome.importAnchor.hostBasis, hostBasis)) {
    return createProductionTextObstruction(
      ProductionTextObstructionCodes.Open,
      request.atMs,
      `Echo host anchored ${request.bufferKey} to bytes other than the opened file's`
    );
  }
  return {
    kind: ProductionTextSessionOutcomeKinds.Opened,
    bufferId: outcome.bufferId,
    textBasis: fullTextBasis(outcome.headId, outcome.byteLength),
    importAnchor: productionTextImportAnchor(outcome.importAnchor)
  };
}
async function observeWindow(host, request) {
  const startByte = request.byteRange.startByte.value;
  const endByte = Math.min(
    request.byteRange.endByte.value,
    startByte + request.aperture.maxBytes
  );
  const outcome = await host.observeWindow({
    bufferId: request.bufferId,
    basisHeadId: request.basisHeadId,
    startByte,
    endByte,
    maxBytes: request.aperture.maxBytes
  });
  if (outcome.kind === EchoTextHostOutcomeKinds.Obstructed) {
    return createProductionTextObstruction(
      ProductionTextObstructionCodes.Query,
      request.atMs,
      outcome.message
    );
  }
  return observedWindow(outcome, request);
}
async function declareCheckpoint(host, request) {
  const outcome = await host.declareCheckpoint({
    bufferId: request.bufferId,
    basisHeadId: request.basisHeadId,
    reason: checkpointReason(request.checkpointKind)
  });
  if (outcome.kind === EchoTextHostOutcomeKinds.Obstructed) {
    return createProductionTextObstruction(
      ProductionTextObstructionCodes.Checkpoint,
      request.atMs,
      outcome.message
    );
  }
  return checkpointDeclared(outcome, request.checkpointKind);
}
function checkpointDeclared(outcome, checkpointKind) {
  return {
    kind: ProductionTextSessionOutcomeKinds.Checkpointed,
    result: {
      textBasis: fullTextBasis(outcome.basisHeadId, outcome.basisByteLength),
      bufferVersion: outcome.bufferVersion,
      checkpointId: outcome.checkpointId,
      checkpointKind,
      receiptId: outcome.receiptId,
      admittedTickId: outcome.admittedTickId
    }
  };
}
function checkpointReason(checkpointKind) {
  if (!Object.hasOwn(CHECKPOINT_REASONS, checkpointKind)) {
    throw new TypeError(`Unsupported checkpoint kind: ${String(checkpointKind)}`);
  }
  return CHECKPOINT_REASONS[checkpointKind];
}
function unsupportedOperation(code, request) {
  return Promise.resolve(createProductionTextObstruction(
    code,
    request.atMs,
    UNSUPPORTED_CORRIDOR_MESSAGE
  ));
}
async function applyEdit(host, request) {
  const outcome = await host.replaceRange({
    bufferId: request.bufferId,
    startByte: request.startByte.value,
    endByte: request.endByte.value,
    insertText: request.insertText
  });
  if (outcome.kind === EchoTextHostOutcomeKinds.Obstructed) {
    return createProductionTextObstruction(
      ProductionTextObstructionCodes.Edit,
      request.atMs,
      outcome.message
    );
  }
  return appliedEdit(outcome);
}
function appliedEdit(outcome) {
  return {
    kind: ProductionTextSessionOutcomeKinds.Applied,
    result: {
      buffer: {
        bufferId: outcome.bufferId,
        bufferKey: outcome.bufferKey,
        projectionPath: outcome.projectionPath,
        createdAt: `echo-buffer:${outcome.bufferId}`
      },
      textBasis: fullTextBasis(outcome.headId, outcome.byteLength),
      bufferVersion: outcome.bufferVersion,
      receiptId: outcome.receiptId,
      causalTransition: {
        admittedTickId: outcome.admittedTickId,
        nextHeadId: outcome.headId
      }
    }
  };
}
function observedWindow(outcome, request) {
  const byteRange = textByteRange(outcome.startByte, outcome.endByte);
  return {
    kind: ProductionTextSessionOutcomeKinds.Observed,
    observed: {
      value: observedWindowValue(outcome, request, byteRange),
      evidence: {
        readingId: outcome.readingId
      }
    }
  };
}
function windowProjection(outcome) {
  return {
    basisHeadId: outcome.basisHeadId,
    basis: {
      worldlineId: outcome.worldlineId,
      headId: outcome.basisHeadId,
      rootNodeId: outcome.rootNodeId ?? "",
      byteLength: outcome.byteLength,
      lineCount: outcome.lineCount
    },
    byteRange: {
      startByte: outcome.startByte,
      endByte: outcome.endByte
    },
    text: outcome.text,
    support: outcome.support.map((support) => ({
      leafId: support.leafId,
      blobId: support.blobId,
      contentHash: support.contentHash,
      byteRange: {
        startByte: support.startByte,
        endByte: support.endByte
      }
    }))
  };
}
function windowMaterialization(outcome, byteRange) {
  return {
    key: {
      schemaVersion: JEDIT_TEXT_WINDOW_MATERIALIZATION_SCHEMA_VERSION,
      materializerVersion: JEDIT_TEXT_WINDOW_MATERIALIZER_VERSION,
      basis: {
        worldlineId: outcome.worldlineId,
        headId: outcome.basisHeadId,
        requestFrontierRef: `${outcome.worldlineId}:${outcome.resolvedWorldlineTick}`
      },
      coverage: byteRange,
      observerPlanId: outcome.observerPlanId,
      policyDigest: outcome.packageArtifactHash,
      coordinateDigest: outcome.commitHash,
      cacheKeyDigest: outcome.readingId
    },
    completeness: JEDIT_TEXT_WINDOW_MATERIALIZATION_COMPLETENESS_COMPLETE,
    materializedProjectionBytes: new TextEncoder().encode(outcome.text).length
  };
}
function observedWindowValue(outcome, request, byteRange) {
  const startLine = outcome.lines[0]?.lineNumber ?? request.aperture.cursorLine;
  return {
    readingId: outcome.readingId,
    textBasis: {
      basisHeadId: outcome.basisHeadId,
      byteRange
    },
    projection: windowProjection(outcome),
    materialization: windowMaterialization(outcome, byteRange),
    lines: outcome.lines,
    byteLength: outcome.endByte - outcome.startByte,
    lineCount: outcome.lines.length,
    startLine,
    totalLineCount: outcome.lineCount,
    hasMoreBefore: outcome.startByte > 0,
    hasMoreAfter: outcome.endByte < outcome.byteLength,
    cursorLine: request.aperture.cursorLine,
    viewportLineCount: request.aperture.viewportLineCount,
    truncated: outcome.startByte > request.byteRange.startByte.value || outcome.endByte < request.byteRange.endByte.value
  };
}
function fullTextBasis(headId, byteLength) {
  return {
    basisHeadId: headId,
    byteRange: textByteRange(0, byteLength)
  };
}
function textByteRange(startByte, endByte) {
  return {
    startByte: requiredByteOffset(startByte),
    endByte: requiredByteOffset(endByte)
  };
}
function requiredByteOffset(value) {
  const result = makeByteOffset(value);
  if (!result.ok) {
    throw new InvalidEchoTextEvidenceError(value);
  }
  return result.value;
}
var InvalidEchoTextEvidenceError = class extends Error {
  constructor(value) {
    super(`Echo returned an invalid UTF-8 byte offset: ${value}`);
    this.name = "InvalidEchoTextEvidenceError";
  }
};

// src/adapters/workspace-animation-commands.ts
var INITIAL_TIME_SECONDS = 0;
var DRAWER_DURATION_MS = 160;
var STARTUP_FILE_DRAWER_SPRING_MASS = 1;
var STARTUP_FILE_DRAWER_SPRING_STIFFNESS = 170;
var STARTUP_FILE_DRAWER_SPRING_PRECISION = 1e-3;
var STARTUP_FILE_DRAWER_SPRING = {
  mass: STARTUP_FILE_DRAWER_SPRING_MASS,
  stiffness: STARTUP_FILE_DRAWER_SPRING_STIFFNESS,
  damping: 2 * Math.sqrt(
    STARTUP_FILE_DRAWER_SPRING_STIFFNESS * STARTUP_FILE_DRAWER_SPRING_MASS
  ),
  precision: STARTUP_FILE_DRAWER_SPRING_PRECISION
};
function createWorkspaceTimeTickCmd() {
  return (emit, capabilities) => {
    let timeSeconds = INITIAL_TIME_SECONDS;
    return capabilities.onPulse((dt) => {
      timeSeconds += dt;
      emit({
        type: WorkspaceMessageTypes.TimeTick,
        time: timeSeconds
      });
    });
  };
}
function createWorkspaceNotificationTickCmd() {
  return createNotificationTickCmd((atMs) => ({
    type: WorkspaceMessageTypes.NotificationTick,
    atMs
  }));
}
function createWorkspaceDrawerAnimationCmd(kind, from, to) {
  return [
    animate({
      type: "tween",
      from,
      to,
      duration: DRAWER_DURATION_MS,
      onFrame: (value) => ({ type: WorkspaceMessageTypes.DrawerProgress, kind, value })
    })
  ];
}
function createStartupFileDrawerAnimationCmd(from, to) {
  return [
    animate({
      from,
      to,
      spring: STARTUP_FILE_DRAWER_SPRING,
      onFrame: (value) => ({
        type: WorkspaceMessageTypes.StartupFileDrawerProgress,
        value
      })
    })
  ];
}

// src/generated/i18n.ts
var en = { "footer": { "mode": { "browse": "browse", "insert": "insert", "normal": "normal", "preview": "preview", "settings": "settings", "files": "files", "graft": "graft", "history": "history" }, "context": { "settings": "settings", "graft_empty": "open a file to inspect it", "history_empty": "no Echo evidence yet", "history_count": "Echo evidence: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k move", "enter_change": "enter change", "f2_close": "f2 close", "esc_close": "esc close", "j_k_scroll": "j/k scroll", "f3_source": "f3 source", "f3_preview": "f3 preview", "text_input": "text input", "esc_normal": "esc normal", "ctrl_s_save": "ctrl+s save", "ctrl_t_theme": "ctrl+t theme", "tab_focus": "tab focus", "tab_indent": "tab indent", "ctrl_b_files": "ctrl+b files", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h history", "enter_open": "enter open / toggle", "backspace_up": "backspace up", "ctrl_b_close": "ctrl+b close", "enter_jump": "enter jump", "r_refresh": "r refresh", "ctrl_g_close": "ctrl+g close", "ctrl_h_close": "ctrl+h close", "i_insert": "i insert", "o_open_line": "o open line", "cc_line": "cc line", "cw_word": "cw word", "ce_word_end": "ce word-end", "c0_start": "c0 start", "c_end": "c$ end", "dd_line": "dd line", "dw_word": "dw word", "de_word_end": "de word-end", "d0_start": "d0 start", "d_end": "d$ end", "yy_line": "yy line", "yw_word": "yw word", "ye_word_end": "ye word-end", "y0_start": "y0 start", "y_end": "y$ end", "gg_top": "gg top", "esc_cancel": "esc cancel", "type_filter": "type filter", "arrows_select": "\u2191/\u2193 select", "slash_filter": "/ filter" }, "evidence": { "head": "head", "tick": "tick", "anchor": "anchor", "coverage": "coverage", "complete": "complete", "partial": "partial", "unavailable": "unavailable" }, "status": { "nav": "nav", "filter": "filter", "read_only": "read-only", "modified": "modified", "modified_count": "{count} modified", "pending_count": "{count} pending", "buffer_count": "{count} buffers", "loading": "loading" } }, "history": { "title": "Echo History", "empty": "No Echo evidence yet", "header": "#   tick  kind        status       evidence       summary" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Keybindings" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Footer layout", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "Filepaths", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter to change; saved in ~/.jimrc.", "capture": "Press one key; Esc cancels.", "capturing_value": "Press a key", "space": "Space", "backslash": "Backslash", "invalid_key": "Use one printable key; Esc cancels.", "invalid": ".jimrc is invalid; fix it and retry.", "read_error": "Could not read .jimrc.", "write_error": "Could not save .jimrc; retry.", "unavailable": "Settings cannot be saved in this host.", "capture_hint": "Esc cancels; F2 closes" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Focused + workspace", "footer_per_pane": "Per-pane + workspace", "footer_compact": "Compact", "paths_git_root": "Git root", "paths_absolute": "Fully qualified" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Settings not saved", "save_failed_message": "Could not save ~/.jimrc. Check its JSON and permissions. The setting is unchanged." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Filter files\u2026", "empty": "No matches", "preview_label": "Preview", "preview_loading": "Loading preview\u2026", "preview_binary": "Binary file \u2014 preview unavailable", "preview_unavailable": "Preview unavailable", "preview_truncated": "Preview truncated", "preview_unsaved_buffer": "Unsaved changes; Enter opens them" } };
var fr = { "footer": { "mode": { "browse": "parcourir", "insert": "insertion", "normal": "normal", "preview": "aper\xE7u", "settings": "param\xE8tres", "files": "fichiers", "graft": "graft", "history": "historique" }, "context": { "settings": "param\xE8tres", "graft_empty": "ouvrez un fichier pour l'inspecter", "history_empty": "pas encore de preuve Echo", "history_count": "Preuves Echo : {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k d\xE9placer", "enter_change": "enter changer", "f2_close": "f2 fermer", "esc_close": "esc fermer", "j_k_scroll": "j/k d\xE9filer", "f3_source": "f3 source", "f3_preview": "f3 aper\xE7u", "text_input": "saisie texte", "esc_normal": "esc normal", "ctrl_s_save": "ctrl+s enregistrer", "ctrl_t_theme": "ctrl+t th\xE8me", "tab_focus": "tab focus", "tab_indent": "tab retrait", "ctrl_b_files": "ctrl+b fichiers", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h historique", "enter_open": "entr\xE9e ouvrir / d\xE9plier", "backspace_up": "backspace haut", "ctrl_b_close": "ctrl+b fermer", "enter_jump": "enter aller", "r_refresh": "r actualiser", "ctrl_g_close": "ctrl+g fermer", "ctrl_h_close": "ctrl+h fermer", "i_insert": "i ins\xE9rer", "o_open_line": "o ouvrir ligne", "cc_line": "cc ligne", "cw_word": "cw mot", "ce_word_end": "ce fin mot", "c0_start": "c0 d\xE9but", "c_end": "c$ fin", "dd_line": "dd ligne", "dw_word": "dw mot", "de_word_end": "de fin mot", "d0_start": "d0 d\xE9but", "d_end": "d$ fin", "yy_line": "yy ligne", "yw_word": "yw mot", "ye_word_end": "ye fin mot", "y0_start": "y0 d\xE9but", "y_end": "y$ fin", "gg_top": "gg haut", "esc_cancel": "esc annuler", "type_filter": "saisir le filtre", "arrows_select": "\u2191/\u2193 s\xE9lectionner", "slash_filter": "/ filtrer" }, "evidence": { "head": "t\xEAte", "tick": "tick", "anchor": "ancre", "coverage": "couverture", "complete": "compl\xE8te", "partial": "partielle", "unavailable": "indisponible" }, "status": { "nav": "navigation", "filter": "filtre", "read_only": "lecture seule", "modified": "modifi\xE9", "modified_count": "{count} modifi\xE9s", "pending_count": "{count} en attente", "buffer_count": "{count} tampons", "loading": "chargement" } }, "history": { "title": "Historique Echo", "empty": "Pas encore de preuve Echo", "header": "#   tick  type        statut       preuve         r\xE9sum\xE9" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Raccourcis clavier" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Disposition du pied", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "Chemins", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Entr\xE9e : modifier; fichier ~/.jimrc.", "capture": "Appuyez sur une touche; \xC9chap annule.", "capturing_value": "Appuyez sur une touche", "space": "Espace", "backslash": "Barre oblique inverse", "invalid_key": "Une touche imprimable; \xC9chap annule.", "invalid": ".jimrc invalide; corrigez et r\xE9essayez.", "read_error": "Lecture de .jimrc impossible.", "write_error": "Enregistrement de .jimrc impossible.", "unavailable": "Ce mode ne peut pas enregistrer.", "capture_hint": "\xC9chap annule; F2 ferme" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Focus + espace", "footer_per_pane": "Par panneau + espace", "footer_compact": "Compact", "paths_git_root": "Racine Git", "paths_absolute": "Chemins absolus" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "R\xE9glages non enregistr\xE9s", "save_failed_message": "Impossible d\u2019enregistrer ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Filtrer les fichiers\u2026", "empty": "Aucun r\xE9sultat", "preview_label": "Aper\xE7u", "preview_loading": "Chargement de l\u2019aper\xE7u\u2026", "preview_binary": "Fichier binaire \u2014 aper\xE7u indisponible", "preview_unavailable": "Aper\xE7u indisponible", "preview_truncated": "Aper\xE7u tronqu\xE9", "preview_unsaved_buffer": "Non enregistr\xE9 ; Entr\xE9e ouvre" } };
var it = { "footer": { "mode": { "browse": "sfoglia", "insert": "inserisci", "normal": "normale", "preview": "anteprima", "settings": "impostazioni", "files": "file", "graft": "graft", "history": "cronologia" }, "context": { "settings": "impostazioni", "graft_empty": "apri un file per ispezionarlo", "history_empty": "nessuna prova Echo ancora", "history_count": "Prove Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k muovi", "enter_change": "enter cambia", "f2_close": "f2 chiudi", "esc_close": "esc chiudi", "j_k_scroll": "j/k scorri", "f3_source": "f3 sorgente", "f3_preview": "f3 anteprima", "text_input": "testo", "esc_normal": "esc normale", "ctrl_s_save": "ctrl+s salva", "ctrl_t_theme": "ctrl+t tema", "tab_focus": "tab focus", "tab_indent": "tab rientra", "ctrl_b_files": "ctrl+b file", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h cronologia", "enter_open": "invio apri / espandi", "backspace_up": "backspace su", "ctrl_b_close": "ctrl+b chiudi", "enter_jump": "enter vai", "r_refresh": "r aggiorna", "ctrl_g_close": "ctrl+g chiudi", "ctrl_h_close": "ctrl+h chiudi", "i_insert": "i inserisci", "o_open_line": "o apri riga", "cc_line": "cc riga", "cw_word": "cw parola", "ce_word_end": "ce fine parola", "c0_start": "c0 inizio", "c_end": "c$ fine", "dd_line": "dd riga", "dw_word": "dw parola", "de_word_end": "de fine parola", "d0_start": "d0 inizio", "d_end": "d$ fine", "yy_line": "yy riga", "yw_word": "yw parola", "ye_word_end": "ye fine parola", "y0_start": "y0 inizio", "y_end": "y$ fine", "gg_top": "gg cima", "esc_cancel": "esc annulla", "type_filter": "digita filtro", "arrows_select": "\u2191/\u2193 seleziona", "slash_filter": "/ filtra" }, "evidence": { "head": "testa", "tick": "tick", "anchor": "ancora", "coverage": "copertura", "complete": "completa", "partial": "parziale", "unavailable": "non disponibile" }, "status": { "nav": "navigazione", "filter": "filtro", "read_only": "sola lettura", "modified": "modificato", "modified_count": "{count} modificati", "pending_count": "{count} in attesa", "buffer_count": "{count} buffer", "loading": "caricamento" } }, "history": { "title": "Cronologia Echo", "empty": "Nessuna prova Echo ancora", "header": "#   tick  tipo        stato        prova          riepilogo" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Scorciatoie da tastiera" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Layout pi\xE8 di pagina", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "Percorsi", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Invio per cambiare; file ~/.jimrc.", "capture": "Premi un tasto; Esc annulla.", "capturing_value": "Premi un tasto", "space": "Spazio", "backslash": "Barra inversa", "invalid_key": "Un tasto stampabile; Esc annulla.", "invalid": ".jimrc non valido; correggi e riprova.", "read_error": "Impossibile leggere .jimrc.", "write_error": "Impossibile salvare .jimrc; riprova.", "unavailable": "Questo ambiente non salva le impostazioni.", "capture_hint": "Esc annulla; F2 chiude" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Focus + area di lavoro", "footer_per_pane": "Pannelli + area lavoro", "footer_compact": "Compatto", "paths_git_root": "Radice Git", "paths_absolute": "Percorsi assoluti" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Impostazioni non salvate", "save_failed_message": "Impossibile salvare ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Filtra file\u2026", "empty": "Nessun risultato", "preview_label": "Anteprima", "preview_loading": "Caricamento anteprima\u2026", "preview_binary": "File binario \u2014 anteprima non disponibile", "preview_unavailable": "Anteprima non disponibile", "preview_truncated": "Anteprima troncata", "preview_unsaved_buffer": "Modifiche non salvate; Invio apre" } };
var de = { "footer": { "mode": { "browse": "durchsuchen", "insert": "einf\xFCgen", "normal": "normal", "preview": "vorschau", "settings": "einstellungen", "files": "dateien", "graft": "graft", "history": "verlauf" }, "context": { "settings": "einstellungen", "graft_empty": "datei \xF6ffnen zum pr\xFCfen", "history_empty": "noch keine Echo-Nachweise", "history_count": "Echo-Nachweise: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k bewegen", "enter_change": "enter \xE4ndern", "f2_close": "f2 schlie\xDFen", "esc_close": "esc schlie\xDFen", "j_k_scroll": "j/k scrollen", "f3_source": "f3 quelltext", "f3_preview": "f3 vorschau", "text_input": "texteingabe", "esc_normal": "esc normal", "ctrl_s_save": "ctrl+s speichern", "ctrl_t_theme": "ctrl+t theme", "tab_focus": "tab fokus", "tab_indent": "tab einr\xFCcken", "ctrl_b_files": "ctrl+b dateien", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h verlauf", "enter_open": "eingabe \xF6ffnen / aufklappen", "backspace_up": "backspace hoch", "ctrl_b_close": "ctrl+b schlie\xDFen", "enter_jump": "enter springen", "r_refresh": "r aktualisieren", "ctrl_g_close": "ctrl+g schlie\xDFen", "ctrl_h_close": "ctrl+h schlie\xDFen", "i_insert": "i einf\xFCgen", "o_open_line": "o zeile \xF6ffnen", "cc_line": "cc zeile", "cw_word": "cw wort", "ce_word_end": "ce wortende", "c0_start": "c0 anfang", "c_end": "c$ ende", "dd_line": "dd zeile", "dw_word": "dw wort", "de_word_end": "de wortende", "d0_start": "d0 anfang", "d_end": "d$ ende", "yy_line": "yy zeile", "yw_word": "yw wort", "ye_word_end": "ye wortende", "y0_start": "y0 anfang", "y_end": "y$ ende", "gg_top": "gg oben", "esc_cancel": "esc abbrechen", "type_filter": "Filter eingeben", "arrows_select": "\u2191/\u2193 ausw\xE4hlen", "slash_filter": "/ filtern" }, "evidence": { "head": "Kopf", "tick": "Tick", "anchor": "Anker", "coverage": "Abdeckung", "complete": "vollst\xE4ndig", "partial": "teilweise", "unavailable": "nicht verf\xFCgbar" }, "status": { "nav": "Navigation", "filter": "Filter", "read_only": "schreibgesch\xFCtzt", "modified": "ge\xE4ndert", "modified_count": "{count} ge\xE4ndert", "pending_count": "{count} ausstehend", "buffer_count": "{count} Puffer", "loading": "wird geladen" } }, "history": { "title": "Echo-Verlauf", "empty": "Noch keine Echo-Nachweise", "header": "#   tick  art         status       nachweis      zusammenfassung" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Tastenk\xFCrzel" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Fu\xDFzeilenlayout", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "Dateipfade", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter zum \xC4ndern; Datei ~/.jimrc.", "capture": "Taste dr\xFCcken; Esc bricht ab.", "capturing_value": "Taste dr\xFCcken", "space": "Leertaste", "backslash": "R\xFCckstrich", "invalid_key": "Ein druckbares Zeichen; Esc bricht ab.", "invalid": ".jimrc ung\xFCltig; korrigieren und erneut versuchen.", "read_error": ".jimrc konnte nicht gelesen werden.", "write_error": ".jimrc konnte nicht gespeichert werden.", "unavailable": "Diese Umgebung speichert keine Einstellungen.", "capture_hint": "Esc bricht ab; F2 schlie\xDFt" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Fokus + Arbeitsbereich", "footer_per_pane": "Je Bereich + global", "footer_compact": "Kompakt", "paths_git_root": "Git-Wurzel", "paths_absolute": "Vollst\xE4ndige Pfade" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Nicht gespeichert", "save_failed_message": "~/.jimrc konnte nicht gespeichert werden." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Dateien filtern\u2026", "empty": "Keine Treffer", "preview_label": "Vorschau", "preview_loading": "Vorschau wird geladen\u2026", "preview_binary": "Bin\xE4rdatei \u2014 keine Vorschau", "preview_unavailable": "Vorschau nicht verf\xFCgbar", "preview_truncated": "Vorschau gek\xFCrzt", "preview_unsaved_buffer": "Ungespeichert; Enter \xF6ffnet" } };
var es = { "footer": { "mode": { "browse": "explorar", "insert": "insertar", "normal": "normal", "preview": "vista previa", "settings": "ajustes", "files": "archivos", "graft": "graft", "history": "historial" }, "context": { "settings": "ajustes", "graft_empty": "abre un archivo para inspeccionarlo", "history_empty": "sin evidencia Echo todav\xEDa", "history_count": "Evidencia Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k mover", "enter_change": "enter cambiar", "f2_close": "f2 cerrar", "esc_close": "esc cerrar", "j_k_scroll": "j/k desplazar", "f3_source": "f3 fuente", "f3_preview": "f3 vista previa", "text_input": "texto", "esc_normal": "esc normal", "ctrl_s_save": "ctrl+s guardar", "ctrl_t_theme": "ctrl+t tema", "tab_focus": "tab foco", "tab_indent": "tab sangr\xEDa", "ctrl_b_files": "ctrl+b archivos", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h historial", "enter_open": "intro abrir / desplegar", "backspace_up": "backspace arriba", "ctrl_b_close": "ctrl+b cerrar", "enter_jump": "enter saltar", "r_refresh": "r actualizar", "ctrl_g_close": "ctrl+g cerrar", "ctrl_h_close": "ctrl+h cerrar", "i_insert": "i insertar", "o_open_line": "o abrir l\xEDnea", "cc_line": "cc l\xEDnea", "cw_word": "cw palabra", "ce_word_end": "ce fin palabra", "c0_start": "c0 inicio", "c_end": "c$ fin", "dd_line": "dd l\xEDnea", "dw_word": "dw palabra", "de_word_end": "de fin palabra", "d0_start": "d0 inicio", "d_end": "d$ fin", "yy_line": "yy l\xEDnea", "yw_word": "yw palabra", "ye_word_end": "ye fin palabra", "y0_start": "y0 inicio", "y_end": "y$ fin", "gg_top": "gg arriba", "esc_cancel": "esc cancelar", "type_filter": "escribir filtro", "arrows_select": "\u2191/\u2193 seleccionar", "slash_filter": "/ filtrar" }, "evidence": { "head": "cabeza", "tick": "tick", "anchor": "ancla", "coverage": "cobertura", "complete": "completa", "partial": "parcial", "unavailable": "no disponible" }, "status": { "nav": "navegaci\xF3n", "filter": "filtro", "read_only": "solo lectura", "modified": "modificado", "modified_count": "{count} modificados", "pending_count": "{count} pendientes", "buffer_count": "{count} b\xFAferes", "loading": "cargando" } }, "history": { "title": "Historial Echo", "empty": "Sin evidencia Echo todav\xEDa", "header": "#   tick  tipo        estado       evidencia     resumen" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Atajos de teclado" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Dise\xF1o del pie", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "Rutas", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter para cambiar; archivo ~/.jimrc.", "capture": "Pulsa una tecla; Esc cancela.", "capturing_value": "Pulsa una tecla", "space": "Espacio", "backslash": "Barra inversa", "invalid_key": "Una tecla imprimible; Esc cancela.", "invalid": ".jimrc no v\xE1lido; corrige y reintenta.", "read_error": "No se pudo leer .jimrc.", "write_error": "No se pudo guardar .jimrc; reintenta.", "unavailable": "Este entorno no guarda ajustes.", "capture_hint": "Esc cancela; F2 cierra" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Foco + espacio", "footer_per_pane": "Por panel + espacio", "footer_compact": "Compacto", "paths_git_root": "Ra\xEDz de Git", "paths_absolute": "Rutas absolutas" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Ajustes no guardados", "save_failed_message": "No se pudo guardar ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Filtrar archivos\u2026", "empty": "Sin resultados", "preview_label": "Vista previa", "preview_loading": "Cargando vista previa\u2026", "preview_binary": "Archivo binario \u2014 sin vista previa", "preview_unavailable": "Vista previa no disponible", "preview_truncated": "Vista previa truncada", "preview_unsaved_buffer": "Cambios sin guardar; Intro abre" } };
var ko = { "footer": { "mode": { "browse": "\uD0D0\uC0C9", "insert": "\uC0BD\uC785", "normal": "\uC77C\uBC18", "preview": "\uBBF8\uB9AC\uBCF4\uAE30", "settings": "\uC124\uC815", "files": "\uD30C\uC77C", "graft": "Graft", "history": "\uAE30\uB85D" }, "context": { "settings": "\uC124\uC815", "graft_empty": "\uAC80\uC0AC\uD560 \uD30C\uC77C\uC744 \uC5EC\uC138\uC694", "history_empty": "\uC544\uC9C1 Echo \uC99D\uAC70 \uC5C6\uC74C", "history_count": "Echo \uC99D\uAC70: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k \uC774\uB3D9", "enter_change": "enter \uBCC0\uACBD", "f2_close": "f2 \uB2EB\uAE30", "esc_close": "esc \uB2EB\uAE30", "j_k_scroll": "j/k \uC2A4\uD06C\uB864", "f3_source": "f3 \uC18C\uC2A4", "f3_preview": "f3 \uBBF8\uB9AC\uBCF4\uAE30", "text_input": "\uD14D\uC2A4\uD2B8 \uC785\uB825", "esc_normal": "esc \uC77C\uBC18", "ctrl_s_save": "ctrl+s \uC800\uC7A5", "ctrl_t_theme": "ctrl+t \uD14C\uB9C8", "tab_focus": "tab \uD3EC\uCEE4\uC2A4", "tab_indent": "tab \uB4E4\uC5EC\uC4F0\uAE30", "ctrl_b_files": "ctrl+b \uD30C\uC77C", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h \uAE30\uB85D", "enter_open": "enter \uC5F4\uAE30 / \uD3BC\uCE58\uAE30", "backspace_up": "backspace \uC704\uB85C", "ctrl_b_close": "ctrl+b \uB2EB\uAE30", "enter_jump": "enter \uC774\uB3D9", "r_refresh": "r \uC0C8\uB85C\uACE0\uCE68", "ctrl_g_close": "ctrl+g \uB2EB\uAE30", "ctrl_h_close": "ctrl+h \uB2EB\uAE30", "i_insert": "i \uC0BD\uC785", "o_open_line": "o \uC904 \uC5F4\uAE30", "cc_line": "cc \uC904", "cw_word": "cw \uB2E8\uC5B4", "ce_word_end": "ce \uB2E8\uC5B4 \uB05D", "c0_start": "c0 \uC2DC\uC791", "c_end": "c$ \uB05D", "dd_line": "dd \uC904", "dw_word": "dw \uB2E8\uC5B4", "de_word_end": "de \uB2E8\uC5B4 \uB05D", "d0_start": "d0 \uC2DC\uC791", "d_end": "d$ \uB05D", "yy_line": "yy \uC904", "yw_word": "yw \uB2E8\uC5B4", "ye_word_end": "ye \uB2E8\uC5B4 \uB05D", "y0_start": "y0 \uC2DC\uC791", "y_end": "y$ \uB05D", "gg_top": "gg \uB9E8 \uC704", "esc_cancel": "esc \uCDE8\uC18C", "type_filter": "\uD544\uD130 \uC785\uB825", "arrows_select": "\u2191/\u2193 \uC120\uD0DD", "slash_filter": "/ \uD544\uD130" }, "evidence": { "head": "\uD5E4\uB4DC", "tick": "\uD2F1", "anchor": "\uC575\uCEE4", "coverage": "\uBC94\uC704", "complete": "\uC644\uC804", "partial": "\uBD80\uBD84", "unavailable": "\uC0AC\uC6A9 \uBD88\uAC00" }, "status": { "nav": "\uD0D0\uC0C9", "filter": "\uD544\uD130", "read_only": "\uC77D\uAE30 \uC804\uC6A9", "modified": "\uC218\uC815\uB428", "modified_count": "\uC218\uC815 {count}\uAC1C", "pending_count": "\uB300\uAE30 {count}\uAC1C", "buffer_count": "\uBC84\uD37C {count}\uAC1C", "loading": "\uB85C\uB529 \uC911" } }, "history": { "title": "Echo \uAE30\uB85D", "empty": "\uC544\uC9C1 Echo \uC99D\uAC70 \uC5C6\uC74C", "header": "#   tick  \uC885\uB958        \uC0C1\uD0DC         \uC99D\uAC70           \uC694\uC57D" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "\uD0A4 \uBC14\uC778\uB529" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "\uD558\uB2E8 \uD45C\uC2DC \uD615\uC2DD", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\uD30C\uC77C \uACBD\uB85C", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter\uB85C \uBCC0\uACBD; ~/.jimrc\uC5D0 \uC800\uC7A5.", "capture": "\uD0A4\uB97C \uB204\uB974\uC138\uC694; Esc\uB85C \uCDE8\uC18C.", "capturing_value": "\uD0A4\uB97C \uB204\uB974\uC138\uC694", "space": "\uC2A4\uD398\uC774\uC2A4", "backslash": "\uBC31\uC2AC\uB798\uC2DC", "invalid_key": "\uCD9C\uB825 \uAC00\uB2A5\uD55C \uD0A4 \uD558\uB098; Esc\uB85C \uCDE8\uC18C.", "invalid": ".jimrc\uAC00 \uC798\uBABB\uB418\uC5C8\uC2B5\uB2C8\uB2E4. \uC218\uC815 \uD6C4 \uC7AC\uC2DC\uB3C4\uD558\uC138\uC694.", "read_error": ".jimrc\uB97C \uC77D\uC744 \uC218 \uC5C6\uC2B5\uB2C8\uB2E4.", "write_error": ".jimrc\uB97C \uC800\uC7A5\uD560 \uC218 \uC5C6\uC2B5\uB2C8\uB2E4. \uC7AC\uC2DC\uB3C4\uD558\uC138\uC694.", "unavailable": "\uC774 \uD658\uACBD\uC5D0\uC11C\uB294 \uC124\uC815\uC744 \uC800\uC7A5\uD560 \uC218 \uC5C6\uC2B5\uB2C8\uB2E4.", "capture_hint": "Esc \uCDE8\uC18C; F2 \uB2EB\uAE30" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "\uD3EC\uCEE4\uC2A4 + \uC791\uC5C5 \uACF5\uAC04", "footer_per_pane": "\uD328\uB110\uBCC4 + \uC791\uC5C5 \uACF5\uAC04", "footer_compact": "\uAC04\uACB0\uD558\uAC8C", "paths_git_root": "Git \uB8E8\uD2B8 \uAE30\uC900", "paths_absolute": "\uC808\uB300 \uACBD\uB85C" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "\uC124\uC815 \uC800\uC7A5 \uC2E4\uD328", "save_failed_message": "~/.jimrc\uB97C \uC800\uC7A5\uD560 \uC218 \uC5C6\uC2B5\uB2C8\uB2E4. JSON\uACFC \uAD8C\uD55C\uC744 \uD655\uC778\uD558\uC138\uC694." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "\uD30C\uC77C \uD544\uD130\u2026", "empty": "\uC77C\uCE58 \uD56D\uBAA9 \uC5C6\uC74C", "preview_label": "\uBBF8\uB9AC \uBCF4\uAE30", "preview_loading": "\uBBF8\uB9AC \uBCF4\uAE30 \uBD88\uB7EC\uC624\uB294 \uC911\u2026", "preview_binary": "\uBC14\uC774\uB108\uB9AC \uD30C\uC77C \u2014 \uBBF8\uB9AC \uBCF4\uAE30 \uBD88\uAC00", "preview_unavailable": "\uBBF8\uB9AC \uBCF4\uAE30 \uBD88\uAC00", "preview_truncated": "\uBBF8\uB9AC \uBCF4\uAE30 \uC0DD\uB7B5\uB428", "preview_unsaved_buffer": "\uC800\uC7A5 \uC548 \uB41C \uBCC0\uACBD, Enter\uB85C \uC5F4\uAE30" } };
var ja = { "footer": { "mode": { "browse": "\u53C2\u7167", "insert": "\u633F\u5165", "normal": "\u901A\u5E38", "preview": "\u30D7\u30EC\u30D3\u30E5\u30FC", "settings": "\u8A2D\u5B9A", "files": "\u30D5\u30A1\u30A4\u30EB", "graft": "Graft", "history": "\u5C65\u6B74" }, "context": { "settings": "\u8A2D\u5B9A", "graft_empty": "\u691C\u67FB\u3059\u308B\u30D5\u30A1\u30A4\u30EB\u3092\u958B\u304F", "history_empty": "Echo \u8A3C\u62E0\u306F\u307E\u3060\u3042\u308A\u307E\u305B\u3093", "history_count": "Echo \u8A3C\u62E0: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k \u79FB\u52D5", "enter_change": "enter \u5909\u66F4", "f2_close": "f2 \u9589\u3058\u308B", "esc_close": "esc \u9589\u3058\u308B", "j_k_scroll": "j/k \u30B9\u30AF\u30ED\u30FC\u30EB", "f3_source": "f3 \u30BD\u30FC\u30B9", "f3_preview": "f3 \u30D7\u30EC\u30D3\u30E5\u30FC", "text_input": "\u30C6\u30AD\u30B9\u30C8\u5165\u529B", "esc_normal": "esc \u901A\u5E38", "ctrl_s_save": "ctrl+s \u4FDD\u5B58", "ctrl_t_theme": "ctrl+t \u30C6\u30FC\u30DE", "tab_focus": "tab \u30D5\u30A9\u30FC\u30AB\u30B9", "tab_indent": "tab \u30A4\u30F3\u30C7\u30F3\u30C8", "ctrl_b_files": "ctrl+b \u30D5\u30A1\u30A4\u30EB", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h \u5C65\u6B74", "enter_open": "enter \u958B\u304F / \u5C55\u958B", "backspace_up": "backspace \u4E0A\u3078", "ctrl_b_close": "ctrl+b \u9589\u3058\u308B", "enter_jump": "enter \u79FB\u52D5", "r_refresh": "r \u66F4\u65B0", "ctrl_g_close": "ctrl+g \u9589\u3058\u308B", "ctrl_h_close": "ctrl+h \u9589\u3058\u308B", "i_insert": "i \u633F\u5165", "o_open_line": "o \u884C\u3092\u958B\u304F", "cc_line": "cc \u884C", "cw_word": "cw \u5358\u8A9E", "ce_word_end": "ce \u5358\u8A9E\u672B", "c0_start": "c0 \u5148\u982D", "c_end": "c$ \u672B\u5C3E", "dd_line": "dd \u884C", "dw_word": "dw \u5358\u8A9E", "de_word_end": "de \u5358\u8A9E\u672B", "d0_start": "d0 \u5148\u982D", "d_end": "d$ \u672B\u5C3E", "yy_line": "yy \u884C", "yw_word": "yw \u5358\u8A9E", "ye_word_end": "ye \u5358\u8A9E\u672B", "y0_start": "y0 \u5148\u982D", "y_end": "y$ \u672B\u5C3E", "gg_top": "gg \u5148\u982D", "esc_cancel": "esc \u53D6\u6D88", "type_filter": "\u7D5E\u308A\u8FBC\u307F\u5165\u529B", "arrows_select": "\u2191/\u2193 \u9078\u629E", "slash_filter": "/ \u7D5E\u308A\u8FBC\u307F" }, "evidence": { "head": "\u30D8\u30C3\u30C9", "tick": "\u30C6\u30A3\u30C3\u30AF", "anchor": "\u30A2\u30F3\u30AB\u30FC", "coverage": "\u7BC4\u56F2", "complete": "\u5B8C\u5168", "partial": "\u90E8\u5206", "unavailable": "\u5229\u7528\u4E0D\u53EF" }, "status": { "nav": "\u79FB\u52D5", "filter": "\u7D5E\u308A\u8FBC\u307F", "read_only": "\u8AAD\u307F\u53D6\u308A\u5C02\u7528", "modified": "\u5909\u66F4\u3042\u308A", "modified_count": "\u5909\u66F4 {count} \u4EF6", "pending_count": "\u4FDD\u7559 {count} \u4EF6", "buffer_count": "\u30D0\u30C3\u30D5\u30A1 {count} \u4EF6", "loading": "\u8AAD\u307F\u8FBC\u307F\u4E2D" } }, "history": { "title": "Echo \u5C65\u6B74", "empty": "Echo \u8A3C\u62E0\u306F\u307E\u3060\u3042\u308A\u307E\u305B\u3093", "header": "#   tick  \u7A2E\u985E        \u72B6\u614B         \u8A3C\u62E0           \u6982\u8981" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "\u30AD\u30FC\u30D0\u30A4\u30F3\u30C9" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "\u30D5\u30C3\u30BF\u30FC\u306E\u914D\u7F6E", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u30D5\u30A1\u30A4\u30EB\u30D1\u30B9", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter\u3067\u5909\u66F4\u3001~/.jimrc\u306B\u4FDD\u5B58\u3002", "capture": "\u30AD\u30FC\u3092\u62BC\u3057\u3066\u304F\u3060\u3055\u3044\u3002Esc\u3067\u53D6\u6D88\u3002", "capturing_value": "\u30AD\u30FC\u3092\u62BC\u3059", "space": "\u30B9\u30DA\u30FC\u30B9", "backslash": "\u30D0\u30C3\u30AF\u30B9\u30E9\u30C3\u30B7\u30E5", "invalid_key": "\u8868\u793A\u53EF\u80FD\u306A\u30AD\u30FC1\u3064\u3002Esc\u3067\u53D6\u6D88\u3002", "invalid": ".jimrc\u304C\u7121\u52B9\u3067\u3059\u3002\u4FEE\u6B63\u3057\u3066\u518D\u8A66\u884C\u3002", "read_error": ".jimrc\u3092\u8AAD\u307F\u8FBC\u3081\u307E\u305B\u3093\u3002", "write_error": ".jimrc\u3092\u4FDD\u5B58\u3067\u304D\u307E\u305B\u3093\u3002\u518D\u8A66\u884C\u3002", "unavailable": "\u3053\u306E\u74B0\u5883\u3067\u306F\u8A2D\u5B9A\u3092\u4FDD\u5B58\u3067\u304D\u307E\u305B\u3093\u3002", "capture_hint": "Esc\u3067\u53D6\u6D88\u3001F2\u3067\u9589\u3058\u308B" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "\u30D5\u30A9\u30FC\u30AB\u30B9\uFF0B\u4F5C\u696D\u9818\u57DF", "footer_per_pane": "\u30DA\u30A4\u30F3\u5225\uFF0B\u4F5C\u696D\u9818\u57DF", "footer_compact": "\u30B3\u30F3\u30D1\u30AF\u30C8", "paths_git_root": "Git\u30EB\u30FC\u30C8\u76F8\u5BFE", "paths_absolute": "\u7D76\u5BFE\u30D1\u30B9" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "\u8A2D\u5B9A\u3092\u4FDD\u5B58\u3067\u304D\u307E\u305B\u3093", "save_failed_message": "~/.jimrc \u3092\u4FDD\u5B58\u3067\u304D\u307E\u305B\u3093\u3002JSON \u3068\u6A29\u9650\u3092\u78BA\u8A8D\u3057\u3066\u304F\u3060\u3055\u3044\u3002" } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "\u30D5\u30A1\u30A4\u30EB\u3092\u7D5E\u308A\u8FBC\u3080\u2026", "empty": "\u4E00\u81F4\u306A\u3057", "preview_label": "\u30D7\u30EC\u30D3\u30E5\u30FC", "preview_loading": "\u30D7\u30EC\u30D3\u30E5\u30FC\u3092\u8AAD\u307F\u8FBC\u307F\u4E2D\u2026", "preview_binary": "\u30D0\u30A4\u30CA\u30EA\u30D5\u30A1\u30A4\u30EB \u2014 \u30D7\u30EC\u30D3\u30E5\u30FC\u4E0D\u53EF", "preview_unavailable": "\u30D7\u30EC\u30D3\u30E5\u30FC\u4E0D\u53EF", "preview_truncated": "\u30D7\u30EC\u30D3\u30E5\u30FC\u3092\u7701\u7565", "preview_unsaved_buffer": "\u672A\u4FDD\u5B58\u306E\u5909\u66F4\u3002Enter\u3067\u958B\u304F" } };
var zhHans = { "footer": { "mode": { "browse": "\u6D4F\u89C8", "insert": "\u63D2\u5165", "normal": "\u666E\u901A", "preview": "\u9884\u89C8", "settings": "\u8BBE\u7F6E", "files": "\u6587\u4EF6", "graft": "Graft", "history": "\u5386\u53F2" }, "context": { "settings": "\u8BBE\u7F6E", "graft_empty": "\u6253\u5F00\u6587\u4EF6\u4EE5\u68C0\u67E5", "history_empty": "\u8FD8\u6CA1\u6709 Echo \u8BC1\u636E", "history_count": "Echo \u8BC1\u636E: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k \u79FB\u52A8", "enter_change": "enter \u66F4\u6539", "f2_close": "f2 \u5173\u95ED", "esc_close": "esc \u5173\u95ED", "j_k_scroll": "j/k \u6EDA\u52A8", "f3_source": "f3 \u6E90\u7801", "f3_preview": "f3 \u9884\u89C8", "text_input": "\u6587\u672C\u8F93\u5165", "esc_normal": "esc \u666E\u901A", "ctrl_s_save": "ctrl+s \u4FDD\u5B58", "ctrl_t_theme": "ctrl+t \u4E3B\u9898", "tab_focus": "tab \u7126\u70B9", "tab_indent": "tab \u7F29\u8FDB", "ctrl_b_files": "ctrl+b \u6587\u4EF6", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h \u5386\u53F2", "enter_open": "enter \u6253\u5F00 / \u5C55\u5F00", "backspace_up": "backspace \u4E0A\u4E00\u7EA7", "ctrl_b_close": "ctrl+b \u5173\u95ED", "enter_jump": "enter \u8DF3\u8F6C", "r_refresh": "r \u5237\u65B0", "ctrl_g_close": "ctrl+g \u5173\u95ED", "ctrl_h_close": "ctrl+h \u5173\u95ED", "i_insert": "i \u63D2\u5165", "o_open_line": "o \u6253\u5F00\u884C", "cc_line": "cc \u884C", "cw_word": "cw \u8BCD", "ce_word_end": "ce \u8BCD\u5C3E", "c0_start": "c0 \u5F00\u5934", "c_end": "c$ \u7ED3\u5C3E", "dd_line": "dd \u884C", "dw_word": "dw \u8BCD", "de_word_end": "de \u8BCD\u5C3E", "d0_start": "d0 \u5F00\u5934", "d_end": "d$ \u7ED3\u5C3E", "yy_line": "yy \u884C", "yw_word": "yw \u8BCD", "ye_word_end": "ye \u8BCD\u5C3E", "y0_start": "y0 \u5F00\u5934", "y_end": "y$ \u7ED3\u5C3E", "gg_top": "gg \u9876\u90E8", "esc_cancel": "esc \u53D6\u6D88", "type_filter": "\u8F93\u5165\u7B5B\u9009", "arrows_select": "\u2191/\u2193 \u9009\u62E9", "slash_filter": "/ \u7B5B\u9009" }, "evidence": { "head": "\u5934", "tick": "\u65F6\u523B", "anchor": "\u951A\u70B9", "coverage": "\u8986\u76D6", "complete": "\u5B8C\u6574", "partial": "\u90E8\u5206", "unavailable": "\u4E0D\u53EF\u7528" }, "status": { "nav": "\u5BFC\u822A", "filter": "\u7B5B\u9009", "read_only": "\u53EA\u8BFB", "modified": "\u5DF2\u4FEE\u6539", "modified_count": "{count} \u4E2A\u5DF2\u4FEE\u6539", "pending_count": "{count} \u4E2A\u5F85\u5904\u7406", "buffer_count": "{count} \u4E2A\u7F13\u51B2\u533A", "loading": "\u52A0\u8F7D\u4E2D" } }, "history": { "title": "Echo \u5386\u53F2", "empty": "\u8FD8\u6CA1\u6709 Echo \u8BC1\u636E", "header": "#   tick  \u7C7B\u578B        \u72B6\u6001         \u8BC1\u636E           \u6458\u8981" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "\u6309\u952E\u7ED1\u5B9A" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "\u9875\u811A\u5E03\u5C40", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u6587\u4EF6\u8DEF\u5F84", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "\u6309 Enter \u4FEE\u6539\uFF1B\u4FDD\u5B58\u5230 ~/.jimrc\u3002", "capture": "\u6309\u4E00\u4E2A\u952E\uFF1BEsc \u53D6\u6D88\u3002", "capturing_value": "\u6309\u4E00\u4E2A\u952E", "space": "\u7A7A\u683C", "backslash": "\u53CD\u659C\u6760", "invalid_key": "\u4F7F\u7528\u4E00\u4E2A\u53EF\u6253\u5370\u5B57\u7B26\uFF1BEsc \u53D6\u6D88\u3002", "invalid": ".jimrc \u65E0\u6548\uFF1B\u4FEE\u6B63\u540E\u91CD\u8BD5\u3002", "read_error": "\u65E0\u6CD5\u8BFB\u53D6 .jimrc\u3002", "write_error": "\u65E0\u6CD5\u4FDD\u5B58 .jimrc\uFF1B\u8BF7\u91CD\u8BD5\u3002", "unavailable": "\u6B64\u73AF\u5883\u65E0\u6CD5\u4FDD\u5B58\u8BBE\u7F6E\u3002", "capture_hint": "Esc \u53D6\u6D88\uFF1BF2 \u5173\u95ED" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "\u7126\u70B9\u4E0E\u5DE5\u4F5C\u533A", "footer_per_pane": "\u5206\u9762\u677F\u4E0E\u5DE5\u4F5C\u533A", "footer_compact": "\u7D27\u51D1", "paths_git_root": "\u76F8\u5BF9 Git \u6839\u76EE\u5F55", "paths_absolute": "\u7EDD\u5BF9\u8DEF\u5F84" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "\u8BBE\u7F6E\u672A\u4FDD\u5B58", "save_failed_message": "\u65E0\u6CD5\u4FDD\u5B58 ~/.jimrc\u3002\u8BF7\u68C0\u67E5 JSON \u548C\u6743\u9650\u3002" } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "\u7B5B\u9009\u6587\u4EF6\u2026", "empty": "\u65E0\u5339\u914D\u9879", "preview_label": "\u9884\u89C8", "preview_loading": "\u6B63\u5728\u52A0\u8F7D\u9884\u89C8\u2026", "preview_binary": "\u4E8C\u8FDB\u5236\u6587\u4EF6 \u2014 \u65E0\u6CD5\u9884\u89C8", "preview_unavailable": "\u65E0\u6CD5\u9884\u89C8", "preview_truncated": "\u9884\u89C8\u5DF2\u622A\u65AD", "preview_unsaved_buffer": "\u6709\u672A\u4FDD\u5B58\u66F4\u6539\uFF0C\u6309 Enter \u6253\u5F00" } };
var ptBR = { "footer": { "mode": { "browse": "navegar", "insert": "inserir", "normal": "normal", "preview": "pr\xE9via", "settings": "configura\xE7\xF5es", "files": "arquivos", "graft": "graft", "history": "hist\xF3rico" }, "context": { "settings": "configura\xE7\xF5es", "graft_empty": "abra um arquivo para inspecionar", "history_empty": "nenhuma evid\xEAncia Echo ainda", "history_count": "Evid\xEAncias Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k mover", "enter_change": "enter alterar", "f2_close": "f2 fechar", "esc_close": "esc fechar", "j_k_scroll": "j/k rolar", "f3_source": "f3 c\xF3digo", "f3_preview": "f3 pr\xE9via", "text_input": "entrada de texto", "esc_normal": "esc normal", "ctrl_s_save": "ctrl+s salvar", "ctrl_t_theme": "ctrl+t tema", "tab_focus": "tab foco", "tab_indent": "tab recuo", "ctrl_b_files": "ctrl+b arquivos", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h hist\xF3rico", "enter_open": "enter abrir / expandir", "backspace_up": "backspace subir", "ctrl_b_close": "ctrl+b fechar", "enter_jump": "enter ir", "r_refresh": "r atualizar", "ctrl_g_close": "ctrl+g fechar", "ctrl_h_close": "ctrl+h fechar", "i_insert": "i inserir", "o_open_line": "o abrir linha", "cc_line": "cc linha", "cw_word": "cw palavra", "ce_word_end": "ce fim palavra", "c0_start": "c0 in\xEDcio", "c_end": "c$ fim", "dd_line": "dd linha", "dw_word": "dw palavra", "de_word_end": "de fim palavra", "d0_start": "d0 in\xEDcio", "d_end": "d$ fim", "yy_line": "yy linha", "yw_word": "yw palavra", "ye_word_end": "ye fim palavra", "y0_start": "y0 in\xEDcio", "y_end": "y$ fim", "gg_top": "gg topo", "esc_cancel": "esc cancelar", "type_filter": "digitar filtro", "arrows_select": "\u2191/\u2193 selecionar", "slash_filter": "/ filtrar" }, "evidence": { "head": "cabe\xE7a", "tick": "tick", "anchor": "\xE2ncora", "coverage": "cobertura", "complete": "completa", "partial": "parcial", "unavailable": "indispon\xEDvel" }, "status": { "nav": "navega\xE7\xE3o", "filter": "filtro", "read_only": "somente leitura", "modified": "modificado", "modified_count": "{count} modificados", "pending_count": "{count} pendentes", "buffer_count": "{count} buffers", "loading": "carregando" } }, "history": { "title": "Hist\xF3rico Echo", "empty": "Nenhuma evid\xEAncia Echo ainda", "header": "#   tick  tipo        status       evid\xEAncia     resumo" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Atalhos de teclado" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Layout do rodap\xE9", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "Caminhos", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter para alterar; arquivo ~/.jimrc.", "capture": "Pressione uma tecla; Esc cancela.", "capturing_value": "Pressione uma tecla", "space": "Espa\xE7o", "backslash": "Barra invertida", "invalid_key": "Uma tecla imprim\xEDvel; Esc cancela.", "invalid": ".jimrc inv\xE1lido; corrija e tente novamente.", "read_error": "N\xE3o foi poss\xEDvel ler .jimrc.", "write_error": "N\xE3o foi poss\xEDvel salvar .jimrc.", "unavailable": "Este ambiente n\xE3o salva configura\xE7\xF5es.", "capture_hint": "Esc cancela; F2 fecha" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Foco + espa\xE7o", "footer_per_pane": "Por painel + espa\xE7o", "footer_compact": "Compacto", "paths_git_root": "Raiz do Git", "paths_absolute": "Caminhos absolutos" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Configura\xE7\xF5es n\xE3o salvas", "save_failed_message": "N\xE3o foi poss\xEDvel salvar ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Filtrar arquivos\u2026", "empty": "Nenhum resultado", "preview_label": "Pr\xE9via", "preview_loading": "Carregando pr\xE9via\u2026", "preview_binary": "Arquivo bin\xE1rio \u2014 sem pr\xE9via", "preview_unavailable": "Pr\xE9via indispon\xEDvel", "preview_truncated": "Pr\xE9via truncada", "preview_unsaved_buffer": "Altera\xE7\xF5es n\xE3o salvas; Enter abre" } };
var ru = { "footer": { "mode": { "browse": "\u043E\u0431\u0437\u043E\u0440", "insert": "\u0432\u0441\u0442\u0430\u0432\u043A\u0430", "normal": "\u043E\u0431\u044B\u0447\u043D\u044B\u0439", "preview": "\u043F\u0440\u043E\u0441\u043C\u043E\u0442\u0440", "settings": "\u043D\u0430\u0441\u0442\u0440\u043E\u0439\u043A\u0438", "files": "\u0444\u0430\u0439\u043B\u044B", "graft": "graft", "history": "\u0438\u0441\u0442\u043E\u0440\u0438\u044F" }, "context": { "settings": "\u043D\u0430\u0441\u0442\u0440\u043E\u0439\u043A\u0438", "graft_empty": "\u043E\u0442\u043A\u0440\u043E\u0439\u0442\u0435 \u0444\u0430\u0439\u043B \u0434\u043B\u044F \u043F\u0440\u043E\u0432\u0435\u0440\u043A\u0438", "history_empty": "\u043F\u043E\u043A\u0430 \u043D\u0435\u0442 \u0434\u043E\u043A\u0430\u0437\u0430\u0442\u0435\u043B\u044C\u0441\u0442\u0432 Echo", "history_count": "\u0414\u043E\u043A\u0430\u0437\u0430\u0442\u0435\u043B\u044C\u0441\u0442\u0432\u0430 Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k \u043F\u0435\u0440\u0435\u043C\u0435\u0441\u0442\u0438\u0442\u044C", "enter_change": "enter \u0438\u0437\u043C\u0435\u043D\u0438\u0442\u044C", "f2_close": "f2 \u0437\u0430\u043A\u0440\u044B\u0442\u044C", "esc_close": "esc \u0437\u0430\u043A\u0440\u044B\u0442\u044C", "j_k_scroll": "j/k \u043F\u0440\u043E\u043A\u0440\u0443\u0442\u043A\u0430", "f3_source": "f3 \u0438\u0441\u0445\u043E\u0434\u043D\u0438\u043A", "f3_preview": "f3 \u043F\u0440\u043E\u0441\u043C\u043E\u0442\u0440", "text_input": "\u0432\u0432\u043E\u0434 \u0442\u0435\u043A\u0441\u0442\u0430", "esc_normal": "esc \u043E\u0431\u044B\u0447\u043D\u044B\u0439", "ctrl_s_save": "ctrl+s \u0441\u043E\u0445\u0440\u0430\u043D\u0438\u0442\u044C", "ctrl_t_theme": "ctrl+t \u0442\u0435\u043C\u0430", "tab_focus": "tab \u0444\u043E\u043A\u0443\u0441", "tab_indent": "tab \u043E\u0442\u0441\u0442\u0443\u043F", "ctrl_b_files": "ctrl+b \u0444\u0430\u0439\u043B\u044B", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h \u0438\u0441\u0442\u043E\u0440\u0438\u044F", "enter_open": "enter \u043E\u0442\u043A\u0440\u044B\u0442\u044C / \u0440\u0430\u0437\u0432\u0435\u0440\u043D\u0443\u0442\u044C", "backspace_up": "backspace \u0432\u0432\u0435\u0440\u0445", "ctrl_b_close": "ctrl+b \u0437\u0430\u043A\u0440\u044B\u0442\u044C", "enter_jump": "enter \u043F\u0435\u0440\u0435\u0439\u0442\u0438", "r_refresh": "r \u043E\u0431\u043D\u043E\u0432\u0438\u0442\u044C", "ctrl_g_close": "ctrl+g \u0437\u0430\u043A\u0440\u044B\u0442\u044C", "ctrl_h_close": "ctrl+h \u0437\u0430\u043A\u0440\u044B\u0442\u044C", "i_insert": "i \u0432\u0441\u0442\u0430\u0432\u043A\u0430", "o_open_line": "o \u043E\u0442\u043A\u0440\u044B\u0442\u044C \u0441\u0442\u0440\u043E\u043A\u0443", "cc_line": "cc \u0441\u0442\u0440\u043E\u043A\u0430", "cw_word": "cw \u0441\u043B\u043E\u0432\u043E", "ce_word_end": "ce \u043A\u043E\u043D\u0435\u0446 \u0441\u043B\u043E\u0432\u0430", "c0_start": "c0 \u043D\u0430\u0447\u0430\u043B\u043E", "c_end": "c$ \u043A\u043E\u043D\u0435\u0446", "dd_line": "dd \u0441\u0442\u0440\u043E\u043A\u0430", "dw_word": "dw \u0441\u043B\u043E\u0432\u043E", "de_word_end": "de \u043A\u043E\u043D\u0435\u0446 \u0441\u043B\u043E\u0432\u0430", "d0_start": "d0 \u043D\u0430\u0447\u0430\u043B\u043E", "d_end": "d$ \u043A\u043E\u043D\u0435\u0446", "yy_line": "yy \u0441\u0442\u0440\u043E\u043A\u0430", "yw_word": "yw \u0441\u043B\u043E\u0432\u043E", "ye_word_end": "ye \u043A\u043E\u043D\u0435\u0446 \u0441\u043B\u043E\u0432\u0430", "y0_start": "y0 \u043D\u0430\u0447\u0430\u043B\u043E", "y_end": "y$ \u043A\u043E\u043D\u0435\u0446", "gg_top": "gg \u0432\u0435\u0440\u0445", "esc_cancel": "esc \u043E\u0442\u043C\u0435\u043D\u0430", "type_filter": "\u0432\u0432\u043E\u0434 \u0444\u0438\u043B\u044C\u0442\u0440\u0430", "arrows_select": "\u2191/\u2193 \u0432\u044B\u0431\u043E\u0440", "slash_filter": "/ \u0444\u0438\u043B\u044C\u0442\u0440" }, "evidence": { "head": "\u0432\u0435\u0440\u0448\u0438\u043D\u0430", "tick": "\u0442\u0438\u043A", "anchor": "\u044F\u043A\u043E\u0440\u044C", "coverage": "\u043F\u043E\u043A\u0440\u044B\u0442\u0438\u0435", "complete": "\u043F\u043E\u043B\u043D\u043E\u0435", "partial": "\u0447\u0430\u0441\u0442\u0438\u0447\u043D\u043E\u0435", "unavailable": "\u043D\u0435\u0434\u043E\u0441\u0442\u0443\u043F\u043D\u043E" }, "status": { "nav": "\u043D\u0430\u0432\u0438\u0433\u0430\u0446\u0438\u044F", "filter": "\u0444\u0438\u043B\u044C\u0442\u0440", "read_only": "\u0442\u043E\u043B\u044C\u043A\u043E \u0447\u0442\u0435\u043D\u0438\u0435", "modified": "\u0438\u0437\u043C\u0435\u043D\u0451\u043D", "modified_count": "\u0438\u0437\u043C\u0435\u043D\u0435\u043D\u043E: {count}", "pending_count": "\u043E\u0436\u0438\u0434\u0430\u0435\u0442: {count}", "buffer_count": "\u0431\u0443\u0444\u0435\u0440\u043E\u0432: {count}", "loading": "\u0437\u0430\u0433\u0440\u0443\u0437\u043A\u0430" } }, "history": { "title": "\u0418\u0441\u0442\u043E\u0440\u0438\u044F Echo", "empty": "\u041F\u043E\u043A\u0430 \u043D\u0435\u0442 \u0434\u043E\u043A\u0430\u0437\u0430\u0442\u0435\u043B\u044C\u0441\u0442\u0432 Echo", "header": "#   tick  \u0442\u0438\u043F         \u0441\u0442\u0430\u0442\u0443\u0441      \u0434\u043E\u043A\u0430\u0437\u0430\u0442\u0435\u043B\u044C\u0441\u0442\u0432\u043E  \u0441\u0432\u043E\u0434\u043A\u0430" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "\u0421\u043E\u0447\u0435\u0442\u0430\u043D\u0438\u044F \u043A\u043B\u0430\u0432\u0438\u0448" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "\u0412\u0438\u0434 \u0441\u0442\u0440\u043E\u043A\u0438 \u0441\u043E\u0441\u0442\u043E\u044F\u043D\u0438\u044F", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u041F\u0443\u0442\u0438 \u0444\u0430\u0439\u043B\u043E\u0432", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter: \u0438\u0437\u043C\u0435\u043D\u0438\u0442\u044C; \u0444\u0430\u0439\u043B ~/.jimrc.", "capture": "\u041D\u0430\u0436\u043C\u0438\u0442\u0435 \u043A\u043B\u0430\u0432\u0438\u0448\u0443; Esc \u043E\u0442\u043C\u0435\u043D\u044F\u0435\u0442.", "capturing_value": "\u041D\u0430\u0436\u043C\u0438\u0442\u0435 \u043A\u043B\u0430\u0432\u0438\u0448\u0443", "space": "\u041F\u0440\u043E\u0431\u0435\u043B", "backslash": "\u041E\u0431\u0440\u0430\u0442\u043D\u0430\u044F \u043A\u043E\u0441\u0430\u044F \u0447\u0435\u0440\u0442\u0430", "invalid_key": "\u041E\u0434\u0438\u043D \u043F\u0435\u0447\u0430\u0442\u043D\u044B\u0439 \u0441\u0438\u043C\u0432\u043E\u043B; Esc \u043E\u0442\u043C\u0435\u043D\u044F\u0435\u0442.", "invalid": ".jimrc \u043D\u0435\u043A\u043E\u0440\u0440\u0435\u043A\u0442\u0435\u043D; \u0438\u0441\u043F\u0440\u0430\u0432\u044C\u0442\u0435 \u0438 \u043F\u043E\u0432\u0442\u043E\u0440\u0438\u0442\u0435.", "read_error": "\u041D\u0435 \u0443\u0434\u0430\u043B\u043E\u0441\u044C \u043F\u0440\u043E\u0447\u0438\u0442\u0430\u0442\u044C .jimrc.", "write_error": "\u041D\u0435 \u0443\u0434\u0430\u043B\u043E\u0441\u044C \u0441\u043E\u0445\u0440\u0430\u043D\u0438\u0442\u044C .jimrc; \u043F\u043E\u0432\u0442\u043E\u0440\u0438\u0442\u0435.", "unavailable": "\u0412 \u044D\u0442\u043E\u0439 \u0441\u0440\u0435\u0434\u0435 \u043D\u0435\u043B\u044C\u0437\u044F \u0441\u043E\u0445\u0440\u0430\u043D\u044F\u0442\u044C \u043D\u0430\u0441\u0442\u0440\u043E\u0439\u043A\u0438.", "capture_hint": "Esc \u043E\u0442\u043C\u0435\u043D\u0430; F2 \u0437\u0430\u043A\u0440\u044B\u0442\u044C" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "\u0424\u043E\u043A\u0443\u0441 + \u0440\u0430\u0431\u043E\u0447\u0430\u044F \u043E\u0431\u043B\u0430\u0441\u0442\u044C", "footer_per_pane": "\u041F\u043E \u043F\u0430\u043D\u0435\u043B\u044F\u043C + \u043E\u0431\u0449\u0435\u0435", "footer_compact": "\u041A\u043E\u043C\u043F\u0430\u043A\u0442\u043D\u044B\u0439", "paths_git_root": "\u041E\u0442 \u043A\u043E\u0440\u043D\u044F Git", "paths_absolute": "\u0410\u0431\u0441\u043E\u043B\u044E\u0442\u043D\u044B\u0435 \u043F\u0443\u0442\u0438" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "\u041D\u0430\u0441\u0442\u0440\u043E\u0439\u043A\u0438 \u043D\u0435 \u0441\u043E\u0445\u0440\u0430\u043D\u0435\u043D\u044B", "save_failed_message": "\u041D\u0435 \u0443\u0434\u0430\u043B\u043E\u0441\u044C \u0441\u043E\u0445\u0440\u0430\u043D\u0438\u0442\u044C ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "\u0424\u0438\u043B\u044C\u0442\u0440 \u0444\u0430\u0439\u043B\u043E\u0432\u2026", "empty": "\u041D\u0435\u0442 \u0441\u043E\u0432\u043F\u0430\u0434\u0435\u043D\u0438\u0439", "preview_label": "\u041F\u0440\u043E\u0441\u043C\u043E\u0442\u0440", "preview_loading": "\u0417\u0430\u0433\u0440\u0443\u0437\u043A\u0430 \u043F\u0440\u043E\u0441\u043C\u043E\u0442\u0440\u0430\u2026", "preview_binary": "\u0414\u0432\u043E\u0438\u0447\u043D\u044B\u0439 \u0444\u0430\u0439\u043B \u2014 \u043F\u0440\u043E\u0441\u043C\u043E\u0442\u0440 \u043D\u0435\u0434\u043E\u0441\u0442\u0443\u043F\u0435\u043D", "preview_unavailable": "\u041F\u0440\u043E\u0441\u043C\u043E\u0442\u0440 \u043D\u0435\u0434\u043E\u0441\u0442\u0443\u043F\u0435\u043D", "preview_truncated": "\u041F\u0440\u043E\u0441\u043C\u043E\u0442\u0440 \u0441\u043E\u043A\u0440\u0430\u0449\u0451\u043D", "preview_unsaved_buffer": "\u041D\u0435 \u0441\u043E\u0445\u0440\u0430\u043D\u0435\u043D\u043E; Enter \u043E\u0442\u043A\u0440\u043E\u0435\u0442" } };
var ar = { "footer": { "mode": { "browse": "\u062A\u0635\u0641\u062D", "insert": "\u0625\u062F\u0631\u0627\u062C", "normal": "\u0639\u0627\u062F\u064A", "preview": "\u0645\u0639\u0627\u064A\u0646\u0629", "settings": "\u0625\u0639\u062F\u0627\u062F\u0627\u062A", "files": "\u0645\u0644\u0641\u0627\u062A", "graft": "Graft", "history": "\u0627\u0644\u0633\u062C\u0644" }, "context": { "settings": "\u0625\u0639\u062F\u0627\u062F\u0627\u062A", "graft_empty": "\u0627\u0641\u062A\u062D \u0645\u0644\u0641\u0627 \u0644\u0641\u062D\u0635\u0647", "history_empty": "\u0644\u0627 \u062A\u0648\u062C\u062F \u0623\u062F\u0644\u0629 Echo \u0628\u0639\u062F", "history_count": "\u0623\u062F\u0644\u0629 Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k \u062A\u062D\u0631\u064A\u0643", "enter_change": "enter \u062A\u063A\u064A\u064A\u0631", "f2_close": "f2 \u0625\u063A\u0644\u0627\u0642", "esc_close": "esc \u0625\u063A\u0644\u0627\u0642", "j_k_scroll": "j/k \u062A\u0645\u0631\u064A\u0631", "f3_source": "f3 \u0627\u0644\u0645\u0635\u062F\u0631", "f3_preview": "f3 \u0645\u0639\u0627\u064A\u0646\u0629", "text_input": "\u0625\u062F\u062E\u0627\u0644 \u0646\u0635", "esc_normal": "esc \u0639\u0627\u062F\u064A", "ctrl_s_save": "ctrl+s \u062D\u0641\u0638", "ctrl_t_theme": "ctrl+t \u0633\u0645\u0629", "tab_focus": "tab \u062A\u0631\u0643\u064A\u0632", "tab_indent": "tab \u0625\u0632\u0627\u062D\u0629", "ctrl_b_files": "ctrl+b \u0645\u0644\u0641\u0627\u062A", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h \u0633\u062C\u0644", "enter_open": "enter \u0641\u062A\u062D / \u062A\u0648\u0633\u064A\u0639", "backspace_up": "backspace \u0623\u0639\u0644\u0649", "ctrl_b_close": "ctrl+b \u0625\u063A\u0644\u0627\u0642", "enter_jump": "enter \u0627\u0646\u062A\u0642\u0627\u0644", "r_refresh": "r \u062A\u062D\u062F\u064A\u062B", "ctrl_g_close": "ctrl+g \u0625\u063A\u0644\u0627\u0642", "ctrl_h_close": "ctrl+h \u0625\u063A\u0644\u0627\u0642", "i_insert": "i \u0625\u062F\u0631\u0627\u062C", "o_open_line": "o \u0641\u062A\u062D \u0633\u0637\u0631", "cc_line": "cc \u0633\u0637\u0631", "cw_word": "cw \u0643\u0644\u0645\u0629", "ce_word_end": "ce \u0646\u0647\u0627\u064A\u0629 \u0643\u0644\u0645\u0629", "c0_start": "c0 \u0628\u062F\u0627\u064A\u0629", "c_end": "c$ \u0646\u0647\u0627\u064A\u0629", "dd_line": "dd \u0633\u0637\u0631", "dw_word": "dw \u0643\u0644\u0645\u0629", "de_word_end": "de \u0646\u0647\u0627\u064A\u0629 \u0643\u0644\u0645\u0629", "d0_start": "d0 \u0628\u062F\u0627\u064A\u0629", "d_end": "d$ \u0646\u0647\u0627\u064A\u0629", "yy_line": "yy \u0633\u0637\u0631", "yw_word": "yw \u0643\u0644\u0645\u0629", "ye_word_end": "ye \u0646\u0647\u0627\u064A\u0629 \u0643\u0644\u0645\u0629", "y0_start": "y0 \u0628\u062F\u0627\u064A\u0629", "y_end": "y$ \u0646\u0647\u0627\u064A\u0629", "gg_top": "gg \u0623\u0639\u0644\u0649", "esc_cancel": "esc \u0625\u0644\u063A\u0627\u0621", "type_filter": "\u0627\u0643\u062A\u0628 \u0644\u0644\u062A\u0635\u0641\u064A\u0629", "arrows_select": "\u2191/\u2193 \u062A\u062D\u062F\u064A\u062F", "slash_filter": "/ \u062A\u0635\u0641\u064A\u0629" }, "evidence": { "head": "\u0627\u0644\u0631\u0623\u0633", "tick": "\u0627\u0644\u0646\u0628\u0636\u0629", "anchor": "\u0627\u0644\u0645\u0631\u0633\u0627\u0629", "coverage": "\u0627\u0644\u062A\u063A\u0637\u064A\u0629", "complete": "\u0643\u0627\u0645\u0644\u0629", "partial": "\u062C\u0632\u0626\u064A\u0629", "unavailable": "\u063A\u064A\u0631 \u0645\u062A\u0627\u062D\u0629" }, "status": { "nav": "\u062A\u0646\u0642\u0644", "filter": "\u062A\u0635\u0641\u064A\u0629", "read_only": "\u0644\u0644\u0642\u0631\u0627\u0621\u0629 \u0641\u0642\u0637", "modified": "\u0645\u0639\u062F\u0651\u0644", "modified_count": "{count} \u0645\u0639\u062F\u0651\u0644", "pending_count": "{count} \u0645\u0639\u0644\u0651\u0642", "buffer_count": "{count} \u0645\u062E\u0627\u0632\u0646", "loading": "\u062C\u0627\u0631 \u0627\u0644\u062A\u062D\u0645\u064A\u0644" } }, "history": { "title": "\u0633\u062C\u0644 Echo", "empty": "\u0644\u0627 \u062A\u0648\u062C\u062F \u0623\u062F\u0644\u0629 Echo \u0628\u0639\u062F", "header": "#   tick  \u0627\u0644\u0646\u0648\u0639       \u0627\u0644\u062D\u0627\u0644\u0629      \u0627\u0644\u062F\u0644\u064A\u0644         \u0627\u0644\u0645\u0644\u062E\u0635" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "\u0627\u062E\u062A\u0635\u0627\u0631\u0627\u062A \u0644\u0648\u062D\u0629 \u0627\u0644\u0645\u0641\u0627\u062A\u064A\u062D" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "\u062A\u062E\u0637\u064A\u0637 \u0627\u0644\u062A\u0630\u064A\u064A\u0644", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u0645\u0633\u0627\u0631\u0627\u062A \u0627\u0644\u0645\u0644\u0641\u0627\u062A", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter \u0644\u0644\u062A\u063A\u064A\u064A\u0631\u061B \u0627\u0644\u062D\u0641\u0638 \u0641\u064A ~/.jimrc.", "capture": "\u0627\u0636\u063A\u0637 \u0645\u0641\u062A\u0627\u062D\u064B\u0627\u061B Esc \u0644\u0644\u0625\u0644\u063A\u0627\u0621.", "capturing_value": "\u0627\u0636\u063A\u0637 \u0645\u0641\u062A\u0627\u062D\u064B\u0627", "space": "\u0645\u0633\u0627\u0641\u0629", "backslash": "\u0634\u0631\u0637\u0629 \u0645\u0627\u0626\u0644\u0629 \u0639\u0643\u0633\u064A\u0629", "invalid_key": "\u062D\u0631\u0641 \u0648\u0627\u062D\u062F \u0642\u0627\u0628\u0644 \u0644\u0644\u0637\u0628\u0627\u0639\u0629\u061B Esc \u0644\u0644\u0625\u0644\u063A\u0627\u0621.", "invalid": "\u0645\u0644\u0641 .jimrc \u063A\u064A\u0631 \u0635\u0627\u0644\u062D\u061B \u0623\u0635\u0644\u062D\u0647 \u0648\u0623\u0639\u062F \u0627\u0644\u0645\u062D\u0627\u0648\u0644\u0629.", "read_error": "\u062A\u0639\u0630\u0631\u062A \u0642\u0631\u0627\u0621\u0629 .jimrc.", "write_error": "\u062A\u0639\u0630\u0631 \u062D\u0641\u0638 .jimrc\u061B \u0623\u0639\u062F \u0627\u0644\u0645\u062D\u0627\u0648\u0644\u0629.", "unavailable": "\u0644\u0627 \u064A\u0645\u0643\u0646 \u062D\u0641\u0638 \u0627\u0644\u0625\u0639\u062F\u0627\u062F\u0627\u062A \u0641\u064A \u0647\u0630\u0647 \u0627\u0644\u0628\u064A\u0626\u0629.", "capture_hint": "Esc \u0644\u0644\u0625\u0644\u063A\u0627\u0621\u061B F2 \u0644\u0644\u0625\u063A\u0644\u0627\u0642" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "\u0627\u0644\u062A\u0631\u0643\u064A\u0632 \u0648\u0645\u0633\u0627\u062D\u0629 \u0627\u0644\u0639\u0645\u0644", "footer_per_pane": "\u0644\u0643\u0644 \u0644\u0648\u062D\u0629 \u0648\u0645\u0633\u0627\u062D\u0629 \u0627\u0644\u0639\u0645\u0644", "footer_compact": "\u0645\u0636\u063A\u0648\u0637", "paths_git_root": "\u062C\u0630\u0631 Git", "paths_absolute": "\u0645\u0633\u0627\u0631\u0627\u062A \u0643\u0627\u0645\u0644\u0629" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "\u0644\u0645 \u062A\u064F\u062D\u0641\u0638 \u0627\u0644\u0625\u0639\u062F\u0627\u062F\u0627\u062A", "save_failed_message": "\u062A\u0639\u0630\u0631 \u062D\u0641\u0638 ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "\u062A\u0635\u0641\u064A\u0629 \u0627\u0644\u0645\u0644\u0641\u0627\u062A\u2026", "empty": "\u0644\u0627 \u0646\u062A\u0627\u0626\u062C", "preview_label": "\u0645\u0639\u0627\u064A\u0646\u0629", "preview_loading": "\u062C\u0627\u0631\u064D \u062A\u062D\u0645\u064A\u0644 \u0627\u0644\u0645\u0639\u0627\u064A\u0646\u0629\u2026", "preview_binary": "\u0645\u0644\u0641 \u062B\u0646\u0627\u0626\u064A \u2014 \u0627\u0644\u0645\u0639\u0627\u064A\u0646\u0629 \u063A\u064A\u0631 \u0645\u062A\u0627\u062D\u0629", "preview_unavailable": "\u0627\u0644\u0645\u0639\u0627\u064A\u0646\u0629 \u063A\u064A\u0631 \u0645\u062A\u0627\u062D\u0629", "preview_truncated": "\u0627\u0644\u0645\u0639\u0627\u064A\u0646\u0629 \u0645\u062E\u062A\u0635\u0631\u0629", "preview_unsaved_buffer": "\u062A\u063A\u064A\u064A\u0631\u0627\u062A \u063A\u064A\u0631 \u0645\u062D\u0641\u0648\u0638\u0629\u061B Enter \u064A\u0641\u062A\u062D\u0647\u0627" } };
var id = { "footer": { "mode": { "browse": "jelajah", "insert": "sisip", "normal": "normal", "preview": "pratinjau", "settings": "pengaturan", "files": "berkas", "graft": "graft", "history": "riwayat" }, "context": { "settings": "pengaturan", "graft_empty": "buka berkas untuk diperiksa", "history_empty": "belum ada bukti Echo", "history_count": "Bukti Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k pindah", "enter_change": "enter ubah", "f2_close": "f2 tutup", "esc_close": "esc tutup", "j_k_scroll": "j/k gulir", "f3_source": "f3 sumber", "f3_preview": "f3 pratinjau", "text_input": "input teks", "esc_normal": "esc normal", "ctrl_s_save": "ctrl+s simpan", "ctrl_t_theme": "ctrl+t tema", "tab_focus": "tab fokus", "tab_indent": "tab inden", "ctrl_b_files": "ctrl+b berkas", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h riwayat", "enter_open": "enter buka / luaskan", "backspace_up": "backspace naik", "ctrl_b_close": "ctrl+b tutup", "enter_jump": "enter lompat", "r_refresh": "r segarkan", "ctrl_g_close": "ctrl+g tutup", "ctrl_h_close": "ctrl+h tutup", "i_insert": "i sisip", "o_open_line": "o buka baris", "cc_line": "cc baris", "cw_word": "cw kata", "ce_word_end": "ce akhir kata", "c0_start": "c0 awal", "c_end": "c$ akhir", "dd_line": "dd baris", "dw_word": "dw kata", "de_word_end": "de akhir kata", "d0_start": "d0 awal", "d_end": "d$ akhir", "yy_line": "yy baris", "yw_word": "yw kata", "ye_word_end": "ye akhir kata", "y0_start": "y0 awal", "y_end": "y$ akhir", "gg_top": "gg atas", "esc_cancel": "esc batal", "type_filter": "ketik filter", "arrows_select": "\u2191/\u2193 pilih", "slash_filter": "/ filter" }, "evidence": { "head": "kepala", "tick": "tick", "anchor": "jangkar", "coverage": "cakupan", "complete": "lengkap", "partial": "sebagian", "unavailable": "tidak tersedia" }, "status": { "nav": "navigasi", "filter": "filter", "read_only": "hanya baca", "modified": "diubah", "modified_count": "{count} diubah", "pending_count": "{count} tertunda", "buffer_count": "{count} buffer", "loading": "memuat" } }, "history": { "title": "Riwayat Echo", "empty": "Belum ada bukti Echo", "header": "#   tick  jenis       status      bukti         ringkasan" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Pintasan papan ketik" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Tata letak footer", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "Jalur berkas", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter untuk ubah; simpan ~/.jimrc.", "capture": "Tekan satu tombol; Esc batal.", "capturing_value": "Tekan tombol", "space": "Spasi", "backslash": "Garis miring terbalik", "invalid_key": "Satu karakter tercetak; Esc batal.", "invalid": ".jimrc tidak valid; perbaiki dan coba lagi.", "read_error": "Tidak dapat membaca .jimrc.", "write_error": "Tidak dapat menyimpan .jimrc; coba lagi.", "unavailable": "Lingkungan ini tidak menyimpan pengaturan.", "capture_hint": "Esc batal; F2 tutup" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Fokus + ruang kerja", "footer_per_pane": "Per panel + ruang kerja", "footer_compact": "Ringkas", "paths_git_root": "Akar Git", "paths_absolute": "Jalur lengkap" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Pengaturan tidak disimpan", "save_failed_message": "Tidak dapat menyimpan ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Filter berkas\u2026", "empty": "Tidak ada hasil", "preview_label": "Pratinjau", "preview_loading": "Memuat pratinjau\u2026", "preview_binary": "Berkas biner \u2014 pratinjau tidak tersedia", "preview_unavailable": "Pratinjau tidak tersedia", "preview_truncated": "Pratinjau dipotong", "preview_unsaved_buffer": "Belum disimpan; Enter membuka" } };
var tr = { "footer": { "mode": { "browse": "g\xF6zat", "insert": "ekle", "normal": "normal", "preview": "\xF6nizleme", "settings": "ayarlar", "files": "dosyalar", "graft": "graft", "history": "ge\xE7mi\u015F" }, "context": { "settings": "ayarlar", "graft_empty": "incelemek i\xE7in dosya a\xE7", "history_empty": "hen\xFCz Echo kan\u0131t\u0131 yok", "history_count": "Echo kan\u0131t\u0131: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k ta\u015F\u0131", "enter_change": "enter de\u011Fi\u015Ftir", "f2_close": "f2 kapat", "esc_close": "esc kapat", "j_k_scroll": "j/k kayd\u0131r", "f3_source": "f3 kaynak", "f3_preview": "f3 \xF6nizleme", "text_input": "metin giri\u015Fi", "esc_normal": "esc normal", "ctrl_s_save": "ctrl+s kaydet", "ctrl_t_theme": "ctrl+t tema", "tab_focus": "tab odak", "tab_indent": "tab girinti", "ctrl_b_files": "ctrl+b dosyalar", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h ge\xE7mi\u015F", "enter_open": "enter a\xE7 / geni\u015Flet", "backspace_up": "backspace yukar\u0131", "ctrl_b_close": "ctrl+b kapat", "enter_jump": "enter git", "r_refresh": "r yenile", "ctrl_g_close": "ctrl+g kapat", "ctrl_h_close": "ctrl+h kapat", "i_insert": "i ekle", "o_open_line": "o sat\u0131r a\xE7", "cc_line": "cc sat\u0131r", "cw_word": "cw kelime", "ce_word_end": "ce kelime sonu", "c0_start": "c0 ba\u015Flang\u0131\xE7", "c_end": "c$ son", "dd_line": "dd sat\u0131r", "dw_word": "dw kelime", "de_word_end": "de kelime sonu", "d0_start": "d0 ba\u015Flang\u0131\xE7", "d_end": "d$ son", "yy_line": "yy sat\u0131r", "yw_word": "yw kelime", "ye_word_end": "ye kelime sonu", "y0_start": "y0 ba\u015Flang\u0131\xE7", "y_end": "y$ son", "gg_top": "gg \xFCst", "esc_cancel": "esc iptal", "type_filter": "filtre yaz", "arrows_select": "\u2191/\u2193 se\xE7", "slash_filter": "/ filtre" }, "evidence": { "head": "ba\u015F", "tick": "tik", "anchor": "\xE7apa", "coverage": "kapsam", "complete": "tam", "partial": "k\u0131smi", "unavailable": "kullan\u0131lam\u0131yor" }, "status": { "nav": "gezinme", "filter": "filtre", "read_only": "salt okunur", "modified": "de\u011Fi\u015Ftirildi", "modified_count": "{count} de\u011Fi\u015Ftirildi", "pending_count": "{count} bekliyor", "buffer_count": "{count} arabellek", "loading": "y\xFCkleniyor" } }, "history": { "title": "Echo Ge\xE7mi\u015Fi", "empty": "Hen\xFCz Echo kan\u0131t\u0131 yok", "header": "#   tick  t\xFCr         durum       kan\u0131t         \xF6zet" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Tu\u015F atamalar\u0131" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Alt \xE7ubuk d\xFCzeni", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "Dosya yollar\u0131", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter ile de\u011Fi\u015Ftir; dosya ~/.jimrc.", "capture": "Bir tu\u015Fa bas\u0131n; Esc iptal eder.", "capturing_value": "Bir tu\u015Fa bas\u0131n", "space": "Bo\u015Fluk", "backslash": "Ters e\u011Fik \xE7izgi", "invalid_key": "Yazd\u0131r\u0131labilir tek tu\u015F; Esc iptal eder.", "invalid": ".jimrc ge\xE7ersiz; d\xFCzeltip yeniden deneyin.", "read_error": ".jimrc okunamad\u0131.", "write_error": ".jimrc kaydedilemedi; yeniden deneyin.", "unavailable": "Bu ortamda ayarlar kaydedilemez.", "capture_hint": "Esc iptal; F2 kapat" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Odak + \xE7al\u0131\u015Fma alan\u0131", "footer_per_pane": "B\xF6lme + \xE7al\u0131\u015Fma alan\u0131", "footer_compact": "Kompakt", "paths_git_root": "Git k\xF6k\xFC", "paths_absolute": "Tam yollar" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Ayarlar kaydedilmedi", "save_failed_message": "~/.jimrc kaydedilemedi." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Dosyalar\u0131 filtrele\u2026", "empty": "E\u015Fle\u015Fme yok", "preview_label": "\xD6nizleme", "preview_loading": "\xD6nizleme y\xFCkleniyor\u2026", "preview_binary": "\u0130kili dosya \u2014 \xF6nizleme yok", "preview_unavailable": "\xD6nizleme kullan\u0131lam\u0131yor", "preview_truncated": "\xD6nizleme k\u0131salt\u0131ld\u0131", "preview_unsaved_buffer": "Kaydedilmemi\u015F; Enter a\xE7ar" } };
var hi = { "footer": { "mode": { "browse": "\u092C\u094D\u0930\u093E\u0909\u091C\u093C", "insert": "\u0938\u092E\u094D\u092E\u093F\u0932\u093F\u0924", "normal": "\u0938\u093E\u092E\u093E\u0928\u094D\u092F", "preview": "\u092A\u0942\u0930\u094D\u0935\u093E\u0935\u0932\u094B\u0915\u0928", "settings": "\u0938\u0947\u091F\u093F\u0902\u0917", "files": "\u092B\u093E\u0907\u0932\u0947\u0902", "graft": "Graft", "history": "\u0907\u0924\u093F\u0939\u093E\u0938" }, "context": { "settings": "\u0938\u0947\u091F\u093F\u0902\u0917", "graft_empty": "\u091C\u093E\u0902\u091A\u0928\u0947 \u0915\u0947 \u0932\u093F\u090F \u092B\u093E\u0907\u0932 \u0916\u094B\u0932\u0947\u0902", "history_empty": "\u0905\u092D\u0940 \u0915\u094B\u0908 Echo \u092A\u094D\u0930\u092E\u093E\u0923 \u0928\u0939\u0940\u0902", "history_count": "Echo \u092A\u094D\u0930\u092E\u093E\u0923: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k \u091A\u0932\u0947\u0902", "enter_change": "enter \u092C\u0926\u0932\u0947\u0902", "f2_close": "f2 \u092C\u0902\u0926", "esc_close": "esc \u092C\u0902\u0926", "j_k_scroll": "j/k \u0938\u094D\u0915\u094D\u0930\u094B\u0932", "f3_source": "f3 \u0938\u094D\u0930\u094B\u0924", "f3_preview": "f3 \u092A\u0942\u0930\u094D\u0935\u093E\u0935\u0932\u094B\u0915\u0928", "text_input": "\u092A\u093E\u0920 \u0907\u0928\u092A\u0941\u091F", "esc_normal": "esc \u0938\u093E\u092E\u093E\u0928\u094D\u092F", "ctrl_s_save": "ctrl+s \u0938\u0939\u0947\u091C\u0947\u0902", "ctrl_t_theme": "ctrl+t \u0925\u0940\u092E", "tab_focus": "tab \u092B\u094B\u0915\u0938", "tab_indent": "tab \u0907\u0902\u0921\u0947\u0902\u091F", "ctrl_b_files": "ctrl+b \u092B\u093E\u0907\u0932\u0947\u0902", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h \u0907\u0924\u093F\u0939\u093E\u0938", "enter_open": "enter \u0916\u094B\u0932\u0947\u0902 / \u092B\u0948\u0932\u093E\u090F\u0901", "backspace_up": "backspace \u090A\u092A\u0930", "ctrl_b_close": "ctrl+b \u092C\u0902\u0926", "enter_jump": "enter \u091C\u093E\u090F\u0902", "r_refresh": "r \u0924\u093E\u091C\u093C\u093E", "ctrl_g_close": "ctrl+g \u092C\u0902\u0926", "ctrl_h_close": "ctrl+h \u092C\u0902\u0926", "i_insert": "i \u0938\u092E\u094D\u092E\u093F\u0932\u093F\u0924", "o_open_line": "o \u092A\u0902\u0915\u094D\u0924\u093F \u0916\u094B\u0932\u0947\u0902", "cc_line": "cc \u092A\u0902\u0915\u094D\u0924\u093F", "cw_word": "cw \u0936\u092C\u094D\u0926", "ce_word_end": "ce \u0936\u092C\u094D\u0926 \u0905\u0902\u0924", "c0_start": "c0 \u0936\u0941\u0930\u0941\u0906\u0924", "c_end": "c$ \u0905\u0902\u0924", "dd_line": "dd \u092A\u0902\u0915\u094D\u0924\u093F", "dw_word": "dw \u0936\u092C\u094D\u0926", "de_word_end": "de \u0936\u092C\u094D\u0926 \u0905\u0902\u0924", "d0_start": "d0 \u0936\u0941\u0930\u0941\u0906\u0924", "d_end": "d$ \u0905\u0902\u0924", "yy_line": "yy \u092A\u0902\u0915\u094D\u0924\u093F", "yw_word": "yw \u0936\u092C\u094D\u0926", "ye_word_end": "ye \u0936\u092C\u094D\u0926 \u0905\u0902\u0924", "y0_start": "y0 \u0936\u0941\u0930\u0941\u0906\u0924", "y_end": "y$ \u0905\u0902\u0924", "gg_top": "gg \u090A\u092A\u0930", "esc_cancel": "esc \u0930\u0926\u094D\u0926", "type_filter": "\u092B\u093C\u093F\u0932\u094D\u091F\u0930 \u0932\u093F\u0916\u0947\u0902", "arrows_select": "\u2191/\u2193 \u091A\u0941\u0928\u0947\u0902", "slash_filter": "/ \u092B\u093C\u093F\u0932\u094D\u091F\u0930" }, "evidence": { "head": "\u0936\u0940\u0930\u094D\u0937", "tick": "\u091F\u093F\u0915", "anchor": "\u090F\u0902\u0915\u0930", "coverage": "\u0915\u0935\u0930\u0947\u091C", "complete": "\u092A\u0942\u0930\u094D\u0923", "partial": "\u0906\u0902\u0936\u093F\u0915", "unavailable": "\u0905\u0928\u0941\u092A\u0932\u092C\u094D\u0927" }, "status": { "nav": "\u0928\u0947\u0935\u093F\u0917\u0947\u0936\u0928", "filter": "\u092B\u093C\u093F\u0932\u094D\u091F\u0930", "read_only": "\u0915\u0947\u0935\u0932 \u092A\u0922\u093C\u0928\u0947 \u092F\u094B\u0917\u094D\u092F", "modified": "\u092C\u0926\u0932\u093E \u0917\u092F\u093E", "modified_count": "{count} \u092C\u0926\u0932\u0947 \u0917\u090F", "pending_count": "{count} \u0932\u0902\u092C\u093F\u0924", "buffer_count": "{count} \u092C\u092B\u093C\u0930", "loading": "\u0932\u094B\u0921 \u0939\u094B \u0930\u0939\u093E \u0939\u0948" } }, "history": { "title": "Echo \u0907\u0924\u093F\u0939\u093E\u0938", "empty": "\u0905\u092D\u0940 \u0915\u094B\u0908 Echo \u092A\u094D\u0930\u092E\u093E\u0923 \u0928\u0939\u0940\u0902", "header": "#   tick  \u092A\u094D\u0930\u0915\u093E\u0930      \u0938\u094D\u0925\u093F\u0924\u093F      \u092A\u094D\u0930\u092E\u093E\u0923        \u0938\u093E\u0930\u093E\u0902\u0936" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "\u0915\u0940 \u092C\u093E\u0907\u0902\u0921\u093F\u0902\u0917" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "\u092B\u093C\u0941\u091F\u0930 \u0932\u0947\u0906\u0909\u091F", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u092B\u093C\u093E\u0907\u0932 \u092A\u0925", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter \u0938\u0947 \u092C\u0926\u0932\u0947\u0902; ~/.jimrc \u092E\u0947\u0902 \u0938\u0939\u0947\u091C\u0947\u0902\u0964", "capture": "\u090F\u0915 \u0915\u0941\u0902\u091C\u0940 \u0926\u092C\u093E\u090F\u0901; Esc \u0938\u0947 \u0930\u0926\u094D\u0926 \u0915\u0930\u0947\u0902\u0964", "capturing_value": "\u0915\u0941\u0902\u091C\u0940 \u0926\u092C\u093E\u090F\u0901", "space": "\u0938\u094D\u092A\u0947\u0938", "backslash": "\u092C\u0948\u0915\u0938\u094D\u0932\u0948\u0936", "invalid_key": "\u090F\u0915 \u092E\u0941\u0926\u094D\u0930\u0923 \u092F\u094B\u0917\u094D\u092F \u0915\u0941\u0902\u091C\u0940; Esc \u0938\u0947 \u0930\u0926\u094D\u0926 \u0915\u0930\u0947\u0902\u0964", "invalid": ".jimrc \u0905\u092E\u093E\u0928\u094D\u092F \u0939\u0948; \u0938\u0941\u0927\u093E\u0930\u0915\u0930 \u092B\u093F\u0930 \u0915\u094B\u0936\u093F\u0936 \u0915\u0930\u0947\u0902\u0964", "read_error": ".jimrc \u092A\u0922\u093C\u093E \u0928\u0939\u0940\u0902 \u091C\u093E \u0938\u0915\u093E\u0964", "write_error": ".jimrc \u0938\u0939\u0947\u091C\u093E \u0928\u0939\u0940\u0902 \u091C\u093E \u0938\u0915\u093E; \u092B\u093F\u0930 \u0915\u094B\u0936\u093F\u0936 \u0915\u0930\u0947\u0902\u0964", "unavailable": "\u0907\u0938 \u092A\u0930\u093F\u0935\u0947\u0936 \u092E\u0947\u0902 \u0938\u0947\u091F\u093F\u0902\u0917 \u0938\u0939\u0947\u091C\u0940 \u0928\u0939\u0940\u0902 \u091C\u093E \u0938\u0915\u0924\u0940\u0964", "capture_hint": "Esc \u0930\u0926\u094D\u0926; F2 \u092C\u0902\u0926" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "\u092B\u093C\u094B\u0915\u0938 + \u0915\u093E\u0930\u094D\u092F\u0915\u094D\u0937\u0947\u0924\u094D\u0930", "footer_per_pane": "\u092A\u094D\u0930\u0924\u093F \u092A\u0948\u0928\u0932 + \u0915\u093E\u0930\u094D\u092F\u0915\u094D\u0937\u0947\u0924\u094D\u0930", "footer_compact": "\u0938\u0902\u0915\u094D\u0937\u093F\u092A\u094D\u0924", "paths_git_root": "Git \u0930\u0942\u091F", "paths_absolute": "\u092A\u0942\u0930\u094D\u0923 \u092A\u0925" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "\u0938\u0947\u091F\u093F\u0902\u0917 \u0938\u0939\u0947\u091C\u0940 \u0928\u0939\u0940\u0902 \u0917\u0908", "save_failed_message": "~/.jimrc \u0938\u0939\u0947\u091C\u093E \u0928\u0939\u0940\u0902 \u091C\u093E \u0938\u0915\u093E\u0964 JSON \u0914\u0930 \u0905\u0928\u0941\u092E\u0924\u093F\u092F\u093E\u0901 \u091C\u093E\u0901\u091A\u0947\u0902\u0964 \u092B\u093C\u0941\u091F\u0930 \u0932\u0947\u0906\u0909\u091F \u0928\u0939\u0940\u0902 \u092C\u0926\u0932\u093E \u0939\u0948\u0964." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "\u092B\u093C\u093E\u0907\u0932\u0947\u0902 \u091B\u093E\u0901\u091F\u0947\u0902\u2026", "empty": "\u0915\u094B\u0908 \u092E\u0947\u0932 \u0928\u0939\u0940\u0902", "preview_label": "\u092A\u0942\u0930\u094D\u0935\u093E\u0935\u0932\u094B\u0915\u0928", "preview_loading": "\u092A\u0942\u0930\u094D\u0935\u093E\u0935\u0932\u094B\u0915\u0928 \u0932\u094B\u0921 \u0939\u094B \u0930\u0939\u093E \u0939\u0948\u2026", "preview_binary": "\u092C\u093E\u0907\u0928\u0930\u0940 \u092B\u093C\u093E\u0907\u0932 \u2014 \u092A\u0942\u0930\u094D\u0935\u093E\u0935\u0932\u094B\u0915\u0928 \u0909\u092A\u0932\u092C\u094D\u0927 \u0928\u0939\u0940\u0902", "preview_unavailable": "\u092A\u0942\u0930\u094D\u0935\u093E\u0935\u0932\u094B\u0915\u0928 \u0909\u092A\u0932\u092C\u094D\u0927 \u0928\u0939\u0940\u0902", "preview_truncated": "\u092A\u0942\u0930\u094D\u0935\u093E\u0935\u0932\u094B\u0915\u0928 \u0938\u0902\u0915\u094D\u0937\u093F\u092A\u094D\u0924 \u0939\u0948", "preview_unsaved_buffer": "\u0905\u0938\u0939\u0947\u091C\u0947 \u092C\u0926\u0932\u093E\u0935; Enter \u0938\u0947 \u0916\u094B\u0932\u0947\u0902" } };
var nl = { "footer": { "mode": { "browse": "bladeren", "insert": "invoegen", "normal": "normaal", "preview": "voorbeeld", "settings": "instellingen", "files": "bestanden", "graft": "graft", "history": "geschiedenis" }, "context": { "settings": "instellingen", "graft_empty": "open een bestand om te inspecteren", "history_empty": "nog geen Echo-bewijs", "history_count": "Echo-bewijs: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k bewegen", "enter_change": "enter wijzigen", "f2_close": "f2 sluiten", "esc_close": "esc sluiten", "j_k_scroll": "j/k scrollen", "f3_source": "f3 bron", "f3_preview": "f3 voorbeeld", "text_input": "tekstinvoer", "esc_normal": "esc normaal", "ctrl_s_save": "ctrl+s opslaan", "ctrl_t_theme": "ctrl+t thema", "tab_focus": "tab focus", "tab_indent": "tab inspringen", "ctrl_b_files": "ctrl+b bestanden", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h geschiedenis", "enter_open": "enter openen / uitklappen", "backspace_up": "backspace omhoog", "ctrl_b_close": "ctrl+b sluiten", "enter_jump": "enter springen", "r_refresh": "r vernieuwen", "ctrl_g_close": "ctrl+g sluiten", "ctrl_h_close": "ctrl+h sluiten", "i_insert": "i invoegen", "o_open_line": "o regel openen", "cc_line": "cc regel", "cw_word": "cw woord", "ce_word_end": "ce woord-einde", "c0_start": "c0 begin", "c_end": "c$ einde", "dd_line": "dd regel", "dw_word": "dw woord", "de_word_end": "de woord-einde", "d0_start": "d0 begin", "d_end": "d$ einde", "yy_line": "yy regel", "yw_word": "yw woord", "ye_word_end": "ye woord-einde", "y0_start": "y0 begin", "y_end": "y$ einde", "gg_top": "gg boven", "esc_cancel": "esc annuleren", "type_filter": "filter typen", "arrows_select": "\u2191/\u2193 selecteren", "slash_filter": "/ filter" }, "evidence": { "head": "kop", "tick": "tick", "anchor": "anker", "coverage": "dekking", "complete": "volledig", "partial": "gedeeltelijk", "unavailable": "niet beschikbaar" }, "status": { "nav": "navigatie", "filter": "filter", "read_only": "alleen-lezen", "modified": "gewijzigd", "modified_count": "{count} gewijzigd", "pending_count": "{count} in behandeling", "buffer_count": "{count} buffers", "loading": "laden" } }, "history": { "title": "Echo-geschiedenis", "empty": "Nog geen Echo-bewijs", "header": "#   tick  soort       status      bewijs        samenvatting" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Sneltoetsen" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Voettekstindeling", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "Bestandspaden", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter om te wijzigen; ~/.jimrc.", "capture": "Druk op een toets; Esc annuleert.", "capturing_value": "Druk op een toets", "space": "Spatie", "backslash": "Backslash", "invalid_key": "E\xE9n afdrukbare toets; Esc annuleert.", "invalid": ".jimrc ongeldig; herstel en probeer opnieuw.", "read_error": ".jimrc kon niet worden gelezen.", "write_error": ".jimrc kon niet worden opgeslagen.", "unavailable": "Deze omgeving kan instellingen niet opslaan.", "capture_hint": "Esc annuleert; F2 sluit" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Focus + werkruimte", "footer_per_pane": "Per paneel + werkruimte", "footer_compact": "Compact", "paths_git_root": "Git-hoofdmap", "paths_absolute": "Volledige paden" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Instellingen niet bewaard", "save_failed_message": "Kan ~/.jimrc niet opslaan." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Bestanden filteren\u2026", "empty": "Geen resultaten", "preview_label": "Voorbeeld", "preview_loading": "Voorbeeld laden\u2026", "preview_binary": "Binair bestand \u2014 geen voorbeeld", "preview_unavailable": "Voorbeeld niet beschikbaar", "preview_truncated": "Voorbeeld ingekort", "preview_unsaved_buffer": "Niet opgeslagen; Enter opent" } };
var pl = { "footer": { "mode": { "browse": "przegl\u0105daj", "insert": "wstaw", "normal": "normalny", "preview": "podgl\u0105d", "settings": "ustawienia", "files": "pliki", "graft": "graft", "history": "historia" }, "context": { "settings": "ustawienia", "graft_empty": "otw\xF3rz plik do sprawdzenia", "history_empty": "brak jeszcze dowod\xF3w Echo", "history_count": "Dowody Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k przesu\u0144", "enter_change": "enter zmie\u0144", "f2_close": "f2 zamknij", "esc_close": "esc zamknij", "j_k_scroll": "j/k przewi\u0144", "f3_source": "f3 \u017Ar\xF3d\u0142o", "f3_preview": "f3 podgl\u0105d", "text_input": "wpisywanie tekstu", "esc_normal": "esc normalny", "ctrl_s_save": "ctrl+s zapisz", "ctrl_t_theme": "ctrl+t motyw", "tab_focus": "tab fokus", "tab_indent": "tab wci\u0119cie", "ctrl_b_files": "ctrl+b pliki", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h historia", "enter_open": "enter otw\xF3rz / rozwi\u0144", "backspace_up": "backspace w g\xF3r\u0119", "ctrl_b_close": "ctrl+b zamknij", "enter_jump": "enter skocz", "r_refresh": "r od\u015Bwie\u017C", "ctrl_g_close": "ctrl+g zamknij", "ctrl_h_close": "ctrl+h zamknij", "i_insert": "i wstaw", "o_open_line": "o otw\xF3rz lini\u0119", "cc_line": "cc linia", "cw_word": "cw s\u0142owo", "ce_word_end": "ce koniec s\u0142owa", "c0_start": "c0 pocz\u0105tek", "c_end": "c$ koniec", "dd_line": "dd linia", "dw_word": "dw s\u0142owo", "de_word_end": "de koniec s\u0142owa", "d0_start": "d0 pocz\u0105tek", "d_end": "d$ koniec", "yy_line": "yy linia", "yw_word": "yw s\u0142owo", "ye_word_end": "ye koniec s\u0142owa", "y0_start": "y0 pocz\u0105tek", "y_end": "y$ koniec", "gg_top": "gg g\xF3ra", "esc_cancel": "esc anuluj", "type_filter": "wpisz filtr", "arrows_select": "\u2191/\u2193 wybierz", "slash_filter": "/ filtr" }, "evidence": { "head": "g\u0142owa", "tick": "takt", "anchor": "kotwica", "coverage": "pokrycie", "complete": "pe\u0142ne", "partial": "cz\u0119\u015Bciowe", "unavailable": "niedost\u0119pne" }, "status": { "nav": "nawigacja", "filter": "filtr", "read_only": "tylko odczyt", "modified": "zmieniony", "modified_count": "zmienione: {count}", "pending_count": "oczekuj\u0105ce: {count}", "buffer_count": "bufory: {count}", "loading": "\u0142adowanie" } }, "history": { "title": "Historia Echo", "empty": "Brak jeszcze dowod\xF3w Echo", "header": "#   tick  typ         status      dow\xF3d        podsumowanie" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Skr\xF3ty klawiszowe" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "Uk\u0142ad stopki", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u015Acie\u017Cki plik\xF3w", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter zmienia; zapis w ~/.jimrc.", "capture": "Naci\u015Bnij klawisz; Esc anuluje.", "capturing_value": "Naci\u015Bnij klawisz", "space": "Spacja", "backslash": "Uko\u015Bnik odwrotny", "invalid_key": "Jeden drukowalny znak; Esc anuluje.", "invalid": ".jimrc niepoprawny; popraw i spr\xF3buj ponownie.", "read_error": "Nie mo\u017Cna odczyta\u0107 .jimrc.", "write_error": "Nie mo\u017Cna zapisa\u0107 .jimrc; spr\xF3buj ponownie.", "unavailable": "To \u015Brodowisko nie zapisuje ustawie\u0144.", "capture_hint": "Esc anuluje; F2 zamyka" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Fokus + obszar pracy", "footer_per_pane": "Panele + obszar pracy", "footer_compact": "Kompaktowy", "paths_git_root": "Katalog Git", "paths_absolute": "Pe\u0142ne \u015Bcie\u017Cki" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Ustawienia niezapisane", "save_failed_message": "Nie mo\u017Cna zapisa\u0107 ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "Filtruj pliki\u2026", "empty": "Brak wynik\xF3w", "preview_label": "Podgl\u0105d", "preview_loading": "Wczytywanie podgl\u0105du\u2026", "preview_binary": "Plik binarny \u2014 brak podgl\u0105du", "preview_unavailable": "Podgl\u0105d niedost\u0119pny", "preview_truncated": "Podgl\u0105d skr\xF3cony", "preview_unsaved_buffer": "Niezapisane zmiany; Enter otwiera" } };
var vi = { "footer": { "mode": { "browse": "duy\u1EC7t", "insert": "ch\xE8n", "normal": "th\u01B0\u1EDDng", "preview": "xem tr\u01B0\u1EDBc", "settings": "c\xE0i \u0111\u1EB7t", "files": "t\u1EC7p", "graft": "graft", "history": "l\u1ECBch s\u1EED" }, "context": { "settings": "c\xE0i \u0111\u1EB7t", "graft_empty": "m\u1EDF t\u1EC7p \u0111\u1EC3 ki\u1EC3m tra", "history_empty": "ch\u01B0a c\xF3 b\u1EB1ng ch\u1EE9ng Echo", "history_count": "B\u1EB1ng ch\u1EE9ng Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k di chuy\u1EC3n", "enter_change": "enter \u0111\u1ED5i", "f2_close": "f2 \u0111\xF3ng", "esc_close": "esc \u0111\xF3ng", "j_k_scroll": "j/k cu\u1ED9n", "f3_source": "f3 ngu\u1ED3n", "f3_preview": "f3 xem tr\u01B0\u1EDBc", "text_input": "nh\u1EADp v\u0103n b\u1EA3n", "esc_normal": "esc th\u01B0\u1EDDng", "ctrl_s_save": "ctrl+s l\u01B0u", "ctrl_t_theme": "ctrl+t giao di\u1EC7n", "tab_focus": "tab ti\xEAu \u0111i\u1EC3m", "tab_indent": "tab th\u1EE5t l\u1EC1", "ctrl_b_files": "ctrl+b t\u1EC7p", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h l\u1ECBch s\u1EED", "enter_open": "enter m\u1EDF / m\u1EDF r\u1ED9ng", "backspace_up": "backspace l\xEAn", "ctrl_b_close": "ctrl+b \u0111\xF3ng", "enter_jump": "enter nh\u1EA3y", "r_refresh": "r l\xE0m m\u1EDBi", "ctrl_g_close": "ctrl+g \u0111\xF3ng", "ctrl_h_close": "ctrl+h \u0111\xF3ng", "i_insert": "i ch\xE8n", "o_open_line": "o m\u1EDF d\xF2ng", "cc_line": "cc d\xF2ng", "cw_word": "cw t\u1EEB", "ce_word_end": "ce cu\u1ED1i t\u1EEB", "c0_start": "c0 \u0111\u1EA7u", "c_end": "c$ cu\u1ED1i", "dd_line": "dd d\xF2ng", "dw_word": "dw t\u1EEB", "de_word_end": "de cu\u1ED1i t\u1EEB", "d0_start": "d0 \u0111\u1EA7u", "d_end": "d$ cu\u1ED1i", "yy_line": "yy d\xF2ng", "yw_word": "yw t\u1EEB", "ye_word_end": "ye cu\u1ED1i t\u1EEB", "y0_start": "y0 \u0111\u1EA7u", "y_end": "y$ cu\u1ED1i", "gg_top": "gg \u0111\u1EA7u", "esc_cancel": "esc h\u1EE7y", "type_filter": "nh\u1EADp b\u1ED9 l\u1ECDc", "arrows_select": "\u2191/\u2193 ch\u1ECDn", "slash_filter": "/ l\u1ECDc" }, "evidence": { "head": "\u0111\u1EA7u", "tick": "nh\u1ECBp", "anchor": "neo", "coverage": "\u0111\u1ED9 ph\u1EE7", "complete": "\u0111\u1EA7y \u0111\u1EE7", "partial": "m\u1ED9t ph\u1EA7n", "unavailable": "kh\xF4ng kh\u1EA3 d\u1EE5ng" }, "status": { "nav": "\u0111i\u1EC1u h\u01B0\u1EDBng", "filter": "l\u1ECDc", "read_only": "ch\u1EC9 \u0111\u1ECDc", "modified": "\u0111\xE3 s\u1EEDa", "modified_count": "{count} \u0111\xE3 s\u1EEDa", "pending_count": "{count} \u0111ang ch\u1EDD", "buffer_count": "{count} b\u1ED9 \u0111\u1EC7m", "loading": "\u0111ang t\u1EA3i" } }, "history": { "title": "L\u1ECBch s\u1EED Echo", "empty": "Ch\u01B0a c\xF3 b\u1EB1ng ch\u1EE9ng Echo", "header": "#   tick  lo\u1EA1i        tr\u1EA1ng th\xE1i   b\u1EB1ng ch\u1EE9ng   t\xF3m t\u1EAFt" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "Ph\xEDm t\u1EAFt" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "B\u1ED1 c\u1EE5c ch\xE2n trang", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u0110\u01B0\u1EDDng d\u1EABn", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter \u0111\u1EC3 \u0111\u1ED5i; l\u01B0u v\xE0o ~/.jimrc.", "capture": "Nh\u1EA5n m\u1ED9t ph\xEDm; Esc \u0111\u1EC3 h\u1EE7y.", "capturing_value": "Nh\u1EA5n m\u1ED9t ph\xEDm", "space": "D\u1EA5u c\xE1ch", "backslash": "D\u1EA5u g\u1EA1ch ch\xE9o ng\u01B0\u1EE3c", "invalid_key": "M\u1ED9t k\xFD t\u1EF1 in \u0111\u01B0\u1EE3c; Esc \u0111\u1EC3 h\u1EE7y.", "invalid": ".jimrc kh\xF4ng h\u1EE3p l\u1EC7; s\u1EEDa r\u1ED3i th\u1EED l\u1EA1i.", "read_error": "Kh\xF4ng \u0111\u1ECDc \u0111\u01B0\u1EE3c .jimrc.", "write_error": "Kh\xF4ng l\u01B0u \u0111\u01B0\u1EE3c .jimrc; th\u1EED l\u1EA1i.", "unavailable": "M\xF4i tr\u01B0\u1EDDng n\xE0y kh\xF4ng l\u01B0u \u0111\u01B0\u1EE3c c\xE0i \u0111\u1EB7t.", "capture_hint": "Esc h\u1EE7y; F2 \u0111\xF3ng" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "Ti\xEAu \u0111i\u1EC3m + kh\xF4ng gian", "footer_per_pane": "Theo ng\u0103n + kh\xF4ng gian", "footer_compact": "G\u1ECDn", "paths_git_root": "G\u1ED1c Git", "paths_absolute": "\u0110\u01B0\u1EDDng d\u1EABn \u0111\u1EA7y \u0111\u1EE7" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "Ch\u01B0a l\u01B0u c\xE0i \u0111\u1EB7t", "save_failed_message": "Kh\xF4ng th\u1EC3 l\u01B0u ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "L\u1ECDc t\u1EC7p\u2026", "empty": "Kh\xF4ng kh\u1EDBp", "preview_label": "Xem tr\u01B0\u1EDBc", "preview_loading": "\u0110ang t\u1EA3i b\u1EA3n xem tr\u01B0\u1EDBc\u2026", "preview_binary": "T\u1EC7p nh\u1ECB ph\xE2n \u2014 kh\xF4ng th\u1EC3 xem tr\u01B0\u1EDBc", "preview_unavailable": "Kh\xF4ng th\u1EC3 xem tr\u01B0\u1EDBc", "preview_truncated": "B\u1EA3n xem tr\u01B0\u1EDBc b\u1ECB c\u1EAFt", "preview_unsaved_buffer": "Ch\u01B0a l\u01B0u; Enter \u0111\u1EC3 m\u1EDF" } };
var th = { "footer": { "mode": { "browse": "\u0E40\u0E23\u0E35\u0E22\u0E01\u0E14\u0E39", "insert": "\u0E41\u0E17\u0E23\u0E01", "normal": "\u0E1B\u0E01\u0E15\u0E34", "preview": "\u0E14\u0E39\u0E15\u0E31\u0E27\u0E2D\u0E22\u0E48\u0E32\u0E07", "settings": "\u0E15\u0E31\u0E49\u0E07\u0E04\u0E48\u0E32", "files": "\u0E44\u0E1F\u0E25\u0E4C", "graft": "Graft", "history": "\u0E1B\u0E23\u0E30\u0E27\u0E31\u0E15\u0E34" }, "context": { "settings": "\u0E15\u0E31\u0E49\u0E07\u0E04\u0E48\u0E32", "graft_empty": "\u0E40\u0E1B\u0E34\u0E14\u0E44\u0E1F\u0E25\u0E4C\u0E40\u0E1E\u0E37\u0E48\u0E2D\u0E15\u0E23\u0E27\u0E08\u0E2A\u0E2D\u0E1A", "history_empty": "\u0E22\u0E31\u0E07\u0E44\u0E21\u0E48\u0E21\u0E35\u0E2B\u0E25\u0E31\u0E01\u0E10\u0E32\u0E19 Echo", "history_count": "\u0E2B\u0E25\u0E31\u0E01\u0E10\u0E32\u0E19 Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k \u0E22\u0E49\u0E32\u0E22", "enter_change": "enter \u0E40\u0E1B\u0E25\u0E35\u0E48\u0E22\u0E19", "f2_close": "f2 \u0E1B\u0E34\u0E14", "esc_close": "esc \u0E1B\u0E34\u0E14", "j_k_scroll": "j/k \u0E40\u0E25\u0E37\u0E48\u0E2D\u0E19", "f3_source": "f3 \u0E15\u0E49\u0E19\u0E09\u0E1A\u0E31\u0E1A", "f3_preview": "f3 \u0E14\u0E39\u0E15\u0E31\u0E27\u0E2D\u0E22\u0E48\u0E32\u0E07", "text_input": "\u0E1B\u0E49\u0E2D\u0E19\u0E02\u0E49\u0E2D\u0E04\u0E27\u0E32\u0E21", "esc_normal": "esc \u0E1B\u0E01\u0E15\u0E34", "ctrl_s_save": "ctrl+s \u0E1A\u0E31\u0E19\u0E17\u0E36\u0E01", "ctrl_t_theme": "ctrl+t \u0E18\u0E35\u0E21", "tab_focus": "tab \u0E42\u0E1F\u0E01\u0E31\u0E2A", "tab_indent": "tab \u0E40\u0E22\u0E37\u0E49\u0E2D\u0E07", "ctrl_b_files": "ctrl+b \u0E44\u0E1F\u0E25\u0E4C", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h \u0E1B\u0E23\u0E30\u0E27\u0E31\u0E15\u0E34", "enter_open": "enter \u0E40\u0E1B\u0E34\u0E14 / \u0E02\u0E22\u0E32\u0E22", "backspace_up": "backspace \u0E02\u0E36\u0E49\u0E19", "ctrl_b_close": "ctrl+b \u0E1B\u0E34\u0E14", "enter_jump": "enter \u0E44\u0E1B", "r_refresh": "r \u0E23\u0E35\u0E40\u0E1F\u0E23\u0E0A", "ctrl_g_close": "ctrl+g \u0E1B\u0E34\u0E14", "ctrl_h_close": "ctrl+h \u0E1B\u0E34\u0E14", "i_insert": "i \u0E41\u0E17\u0E23\u0E01", "o_open_line": "o \u0E40\u0E1B\u0E34\u0E14\u0E1A\u0E23\u0E23\u0E17\u0E31\u0E14", "cc_line": "cc \u0E1A\u0E23\u0E23\u0E17\u0E31\u0E14", "cw_word": "cw \u0E04\u0E33", "ce_word_end": "ce \u0E08\u0E1A\u0E04\u0E33", "c0_start": "c0 \u0E40\u0E23\u0E34\u0E48\u0E21", "c_end": "c$ \u0E08\u0E1A", "dd_line": "dd \u0E1A\u0E23\u0E23\u0E17\u0E31\u0E14", "dw_word": "dw \u0E04\u0E33", "de_word_end": "de \u0E08\u0E1A\u0E04\u0E33", "d0_start": "d0 \u0E40\u0E23\u0E34\u0E48\u0E21", "d_end": "d$ \u0E08\u0E1A", "yy_line": "yy \u0E1A\u0E23\u0E23\u0E17\u0E31\u0E14", "yw_word": "yw \u0E04\u0E33", "ye_word_end": "ye \u0E08\u0E1A\u0E04\u0E33", "y0_start": "y0 \u0E40\u0E23\u0E34\u0E48\u0E21", "y_end": "y$ \u0E08\u0E1A", "gg_top": "gg \u0E1A\u0E19", "esc_cancel": "esc \u0E22\u0E01\u0E40\u0E25\u0E34\u0E01", "type_filter": "\u0E1E\u0E34\u0E21\u0E1E\u0E4C\u0E15\u0E31\u0E27\u0E01\u0E23\u0E2D\u0E07", "arrows_select": "\u2191/\u2193 \u0E40\u0E25\u0E37\u0E2D\u0E01", "slash_filter": "/ \u0E01\u0E23\u0E2D\u0E07" }, "evidence": { "head": "\u0E40\u0E2E\u0E14", "tick": "\u0E17\u0E34\u0E01", "anchor": "\u0E08\u0E38\u0E14\u0E22\u0E36\u0E14", "coverage": "\u0E04\u0E27\u0E32\u0E21\u0E04\u0E23\u0E2D\u0E1A\u0E04\u0E25\u0E38\u0E21", "complete": "\u0E04\u0E23\u0E1A\u0E16\u0E49\u0E27\u0E19", "partial": "\u0E1A\u0E32\u0E07\u0E2A\u0E48\u0E27\u0E19", "unavailable": "\u0E44\u0E21\u0E48\u0E1E\u0E23\u0E49\u0E2D\u0E21\u0E43\u0E0A\u0E49\u0E07\u0E32\u0E19" }, "status": { "nav": "\u0E19\u0E33\u0E17\u0E32\u0E07", "filter": "\u0E01\u0E23\u0E2D\u0E07", "read_only": "\u0E2D\u0E48\u0E32\u0E19\u0E2D\u0E22\u0E48\u0E32\u0E07\u0E40\u0E14\u0E35\u0E22\u0E27", "modified": "\u0E41\u0E01\u0E49\u0E44\u0E02\u0E41\u0E25\u0E49\u0E27", "modified_count": "\u0E41\u0E01\u0E49\u0E44\u0E02 {count}", "pending_count": "\u0E23\u0E2D\u0E14\u0E33\u0E40\u0E19\u0E34\u0E19\u0E01\u0E32\u0E23 {count}", "buffer_count": "\u0E1A\u0E31\u0E1F\u0E40\u0E1F\u0E2D\u0E23\u0E4C {count}", "loading": "\u0E01\u0E33\u0E25\u0E31\u0E07\u0E42\u0E2B\u0E25\u0E14" } }, "history": { "title": "\u0E1B\u0E23\u0E30\u0E27\u0E31\u0E15\u0E34 Echo", "empty": "\u0E22\u0E31\u0E07\u0E44\u0E21\u0E48\u0E21\u0E35\u0E2B\u0E25\u0E31\u0E01\u0E10\u0E32\u0E19 Echo", "header": "#   tick  \u0E0A\u0E19\u0E34\u0E14       \u0E2A\u0E16\u0E32\u0E19\u0E30       \u0E2B\u0E25\u0E31\u0E01\u0E10\u0E32\u0E19      \u0E2A\u0E23\u0E38\u0E1B" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "\u0E01\u0E32\u0E23\u0E1C\u0E39\u0E01\u0E1B\u0E38\u0E48\u0E21" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "\u0E23\u0E39\u0E1B\u0E41\u0E1A\u0E1A\u0E41\u0E16\u0E1A\u0E25\u0E48\u0E32\u0E07", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u0E40\u0E2A\u0E49\u0E19\u0E17\u0E32\u0E07\u0E44\u0E1F\u0E25\u0E4C", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter \u0E40\u0E1E\u0E37\u0E48\u0E2D\u0E40\u0E1B\u0E25\u0E35\u0E48\u0E22\u0E19; \u0E1A\u0E31\u0E19\u0E17\u0E36\u0E01 ~/.jimrc.", "capture": "\u0E01\u0E14\u0E2B\u0E19\u0E36\u0E48\u0E07\u0E1B\u0E38\u0E48\u0E21; Esc \u0E40\u0E1E\u0E37\u0E48\u0E2D\u0E22\u0E01\u0E40\u0E25\u0E34\u0E01.", "capturing_value": "\u0E01\u0E14\u0E2B\u0E19\u0E36\u0E48\u0E07\u0E1B\u0E38\u0E48\u0E21", "space": "\u0E40\u0E27\u0E49\u0E19\u0E27\u0E23\u0E23\u0E04", "backslash": "\u0E41\u0E1A\u0E47\u0E01\u0E2A\u0E41\u0E25\u0E0A", "invalid_key": "\u0E43\u0E0A\u0E49\u0E2D\u0E31\u0E01\u0E02\u0E23\u0E30\u0E17\u0E35\u0E48\u0E1E\u0E34\u0E21\u0E1E\u0E4C\u0E44\u0E14\u0E49\u0E2B\u0E19\u0E36\u0E48\u0E07\u0E15\u0E31\u0E27; Esc \u0E22\u0E01\u0E40\u0E25\u0E34\u0E01.", "invalid": ".jimrc \u0E44\u0E21\u0E48\u0E16\u0E39\u0E01\u0E15\u0E49\u0E2D\u0E07; \u0E41\u0E01\u0E49\u0E44\u0E02\u0E41\u0E25\u0E49\u0E27\u0E25\u0E2D\u0E07\u0E43\u0E2B\u0E21\u0E48.", "read_error": "\u0E2D\u0E48\u0E32\u0E19 .jimrc \u0E44\u0E21\u0E48\u0E44\u0E14\u0E49.", "write_error": "\u0E1A\u0E31\u0E19\u0E17\u0E36\u0E01 .jimrc \u0E44\u0E21\u0E48\u0E44\u0E14\u0E49; \u0E25\u0E2D\u0E07\u0E43\u0E2B\u0E21\u0E48.", "unavailable": "\u0E2A\u0E20\u0E32\u0E1E\u0E41\u0E27\u0E14\u0E25\u0E49\u0E2D\u0E21\u0E19\u0E35\u0E49\u0E1A\u0E31\u0E19\u0E17\u0E36\u0E01\u0E01\u0E32\u0E23\u0E15\u0E31\u0E49\u0E07\u0E04\u0E48\u0E32\u0E44\u0E21\u0E48\u0E44\u0E14\u0E49.", "capture_hint": "Esc \u0E22\u0E01\u0E40\u0E25\u0E34\u0E01; F2 \u0E1B\u0E34\u0E14" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "\u0E42\u0E1F\u0E01\u0E31\u0E2A + \u0E1E\u0E37\u0E49\u0E19\u0E17\u0E35\u0E48\u0E17\u0E33\u0E07\u0E32\u0E19", "footer_per_pane": "\u0E41\u0E22\u0E01\u0E41\u0E1C\u0E07 + \u0E1E\u0E37\u0E49\u0E19\u0E17\u0E35\u0E48\u0E17\u0E33\u0E07\u0E32\u0E19", "footer_compact": "\u0E01\u0E30\u0E17\u0E31\u0E14\u0E23\u0E31\u0E14", "paths_git_root": "\u0E23\u0E32\u0E01 Git", "paths_absolute": "\u0E40\u0E2A\u0E49\u0E19\u0E17\u0E32\u0E07\u0E40\u0E15\u0E47\u0E21" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "\u0E44\u0E21\u0E48\u0E44\u0E14\u0E49\u0E1A\u0E31\u0E19\u0E17\u0E36\u0E01\u0E01\u0E32\u0E23\u0E15\u0E31\u0E49\u0E07\u0E04\u0E48\u0E32", "save_failed_message": "\u0E1A\u0E31\u0E19\u0E17\u0E36\u0E01 ~/.jimrc \u0E44\u0E21\u0E48\u0E44\u0E14\u0E49 \u0E15\u0E23\u0E27\u0E08\u0E2A\u0E2D\u0E1A JSON \u0E41\u0E25\u0E30\u0E2A\u0E34\u0E17\u0E18\u0E34\u0E4C" } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "\u0E01\u0E23\u0E2D\u0E07\u0E44\u0E1F\u0E25\u0E4C\u2026", "empty": "\u0E44\u0E21\u0E48\u0E1E\u0E1A\u0E1C\u0E25\u0E25\u0E31\u0E1E\u0E18\u0E4C", "preview_label": "\u0E15\u0E31\u0E27\u0E2D\u0E22\u0E48\u0E32\u0E07", "preview_loading": "\u0E01\u0E33\u0E25\u0E31\u0E07\u0E42\u0E2B\u0E25\u0E14\u0E15\u0E31\u0E27\u0E2D\u0E22\u0E48\u0E32\u0E07\u2026", "preview_binary": "\u0E44\u0E1F\u0E25\u0E4C\u0E44\u0E1A\u0E19\u0E32\u0E23\u0E35 \u2014 \u0E44\u0E21\u0E48\u0E2A\u0E32\u0E21\u0E32\u0E23\u0E16\u0E41\u0E2A\u0E14\u0E07\u0E15\u0E31\u0E27\u0E2D\u0E22\u0E48\u0E32\u0E07", "preview_unavailable": "\u0E44\u0E21\u0E48\u0E2A\u0E32\u0E21\u0E32\u0E23\u0E16\u0E41\u0E2A\u0E14\u0E07\u0E15\u0E31\u0E27\u0E2D\u0E22\u0E48\u0E32\u0E07", "preview_truncated": "\u0E15\u0E31\u0E27\u0E2D\u0E22\u0E48\u0E32\u0E07\u0E16\u0E39\u0E01\u0E15\u0E31\u0E14", "preview_unsaved_buffer": "\u0E22\u0E31\u0E07\u0E44\u0E21\u0E48\u0E1A\u0E31\u0E19\u0E17\u0E36\u0E01 \u0E01\u0E14 Enter \u0E40\u0E1E\u0E37\u0E48\u0E2D\u0E40\u0E1B\u0E34\u0E14" } };
var fa = { "footer": { "mode": { "browse": "\u0645\u0631\u0648\u0631", "insert": "\u062F\u0631\u062C", "normal": "\u0639\u0627\u062F\u06CC", "preview": "\u067E\u06CC\u0634\u200C\u0646\u0645\u0627\u06CC\u0634", "settings": "\u062A\u0646\u0638\u06CC\u0645\u0627\u062A", "files": "\u0641\u0627\u06CC\u0644\u200C\u0647\u0627", "graft": "Graft", "history": "\u062A\u0627\u0631\u06CC\u062E\u0686\u0647" }, "context": { "settings": "\u062A\u0646\u0638\u06CC\u0645\u0627\u062A", "graft_empty": "\u0628\u0631\u0627\u06CC \u0628\u0631\u0631\u0633\u06CC \u06CC\u06A9 \u0641\u0627\u06CC\u0644 \u0628\u0627\u0632 \u06A9\u0646\u06CC\u062F", "history_empty": "\u0647\u0646\u0648\u0632 \u0645\u062F\u0631\u06A9 Echo \u0648\u062C\u0648\u062F \u0646\u062F\u0627\u0631\u062F", "history_count": "\u0645\u062F\u0627\u0631\u06A9 Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k \u062D\u0631\u06A9\u062A", "enter_change": "enter \u062A\u063A\u06CC\u06CC\u0631", "f2_close": "f2 \u0628\u0633\u062A\u0646", "esc_close": "esc \u0628\u0633\u062A\u0646", "j_k_scroll": "j/k \u067E\u06CC\u0645\u0627\u06CC\u0634", "f3_source": "f3 \u0645\u0646\u0628\u0639", "f3_preview": "f3 \u067E\u06CC\u0634\u200C\u0646\u0645\u0627\u06CC\u0634", "text_input": "\u0648\u0631\u0648\u062F\u06CC \u0645\u062A\u0646", "esc_normal": "esc \u0639\u0627\u062F\u06CC", "ctrl_s_save": "ctrl+s \u0630\u062E\u06CC\u0631\u0647", "ctrl_t_theme": "ctrl+t \u067E\u0648\u0633\u062A\u0647", "tab_focus": "tab \u062A\u0645\u0631\u06A9\u0632", "tab_indent": "tab \u062A\u0648\u0631\u0641\u062A\u06AF\u06CC", "ctrl_b_files": "ctrl+b \u0641\u0627\u06CC\u0644\u200C\u0647\u0627", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h \u062A\u0627\u0631\u06CC\u062E\u0686\u0647", "enter_open": "enter \u0628\u0627\u0632 \u06A9\u0631\u062F\u0646 / \u06AF\u0633\u062A\u0631\u0634", "backspace_up": "backspace \u0628\u0627\u0644\u0627", "ctrl_b_close": "ctrl+b \u0628\u0633\u062A\u0646", "enter_jump": "enter \u067E\u0631\u0634", "r_refresh": "r \u062A\u0627\u0632\u0647\u200C\u0633\u0627\u0632\u06CC", "ctrl_g_close": "ctrl+g \u0628\u0633\u062A\u0646", "ctrl_h_close": "ctrl+h \u0628\u0633\u062A\u0646", "i_insert": "i \u062F\u0631\u062C", "o_open_line": "o \u0628\u0627\u0632 \u06A9\u0631\u062F\u0646 \u062E\u0637", "cc_line": "cc \u062E\u0637", "cw_word": "cw \u0648\u0627\u0698\u0647", "ce_word_end": "ce \u067E\u0627\u06CC\u0627\u0646 \u0648\u0627\u0698\u0647", "c0_start": "c0 \u0622\u063A\u0627\u0632", "c_end": "c$ \u067E\u0627\u06CC\u0627\u0646", "dd_line": "dd \u062E\u0637", "dw_word": "dw \u0648\u0627\u0698\u0647", "de_word_end": "de \u067E\u0627\u06CC\u0627\u0646 \u0648\u0627\u0698\u0647", "d0_start": "d0 \u0622\u063A\u0627\u0632", "d_end": "d$ \u067E\u0627\u06CC\u0627\u0646", "yy_line": "yy \u062E\u0637", "yw_word": "yw \u0648\u0627\u0698\u0647", "ye_word_end": "ye \u067E\u0627\u06CC\u0627\u0646 \u0648\u0627\u0698\u0647", "y0_start": "y0 \u0622\u063A\u0627\u0632", "y_end": "y$ \u067E\u0627\u06CC\u0627\u0646", "gg_top": "gg \u0628\u0627\u0644\u0627", "esc_cancel": "esc \u0644\u063A\u0648", "type_filter": "\u0646\u0648\u0634\u062A\u0646 \u0641\u06CC\u0644\u062A\u0631", "arrows_select": "\u2191/\u2193 \u0627\u0646\u062A\u062E\u0627\u0628", "slash_filter": "/ \u0641\u06CC\u0644\u062A\u0631" }, "evidence": { "head": "\u0633\u0631", "tick": "\u062A\u06CC\u06A9", "anchor": "\u0644\u0646\u06AF\u0631", "coverage": "\u067E\u0648\u0634\u0634", "complete": "\u06A9\u0627\u0645\u0644", "partial": "\u062C\u0632\u0626\u06CC", "unavailable": "\u062F\u0631 \u062F\u0633\u062A\u0631\u0633 \u0646\u06CC\u0633\u062A" }, "status": { "nav": "\u067E\u06CC\u0645\u0627\u06CC\u0634", "filter": "\u067E\u0627\u0644\u0627\u06CC\u0634", "read_only": "\u0641\u0642\u0637 \u062E\u0648\u0627\u0646\u062F\u0646\u06CC", "modified": "\u0648\u06CC\u0631\u0627\u06CC\u0634\u200C\u0634\u062F\u0647", "modified_count": "{count} \u0648\u06CC\u0631\u0627\u06CC\u0634\u200C\u0634\u062F\u0647", "pending_count": "{count} \u062F\u0631 \u0627\u0646\u062A\u0638\u0627\u0631", "buffer_count": "{count} \u0628\u0627\u0641\u0631", "loading": "\u062F\u0631 \u062D\u0627\u0644 \u0628\u0627\u0631\u06AF\u06CC\u0631\u06CC" } }, "history": { "title": "\u062A\u0627\u0631\u06CC\u062E\u0686\u0647 Echo", "empty": "\u0647\u0646\u0648\u0632 \u0645\u062F\u0631\u06A9 Echo \u0648\u062C\u0648\u062F \u0646\u062F\u0627\u0631\u062F", "header": "#   tick  \u0646\u0648\u0639         \u0648\u0636\u0639\u06CC\u062A      \u0645\u062F\u0631\u06A9         \u062E\u0644\u0627\u0635\u0647" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "\u0645\u06CC\u0627\u0646\u0628\u0631\u0647\u0627\u06CC \u0635\u0641\u062D\u0647\u200C\u06A9\u0644\u06CC\u062F" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "\u0686\u06CC\u062F\u0645\u0627\u0646 \u067E\u0627\u0646\u0648\u0634\u062A", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u0645\u0633\u06CC\u0631 \u067E\u0631\u0648\u0646\u062F\u0647\u200C\u0647\u0627", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter \u0628\u0631\u0627\u06CC \u062A\u063A\u06CC\u06CC\u0631\u061B \u0630\u062E\u06CC\u0631\u0647 \u062F\u0631 ~/.jimrc.", "capture": "\u06CC\u06A9 \u06A9\u0644\u06CC\u062F \u0628\u0632\u0646\u06CC\u062F\u061B Esc \u0628\u0631\u0627\u06CC \u0644\u063A\u0648.", "capturing_value": "\u06CC\u06A9 \u06A9\u0644\u06CC\u062F \u0628\u0632\u0646\u06CC\u062F", "space": "\u0641\u0627\u0635\u0644\u0647", "backslash": "\u0628\u06A9\u200C\u0627\u0633\u0644\u0634", "invalid_key": "\u06CC\u06A9 \u0646\u0648\u06CC\u0633\u0647 \u0642\u0627\u0628\u0644 \u0686\u0627\u067E\u061B Esc \u0628\u0631\u0627\u06CC \u0644\u063A\u0648.", "invalid": ".jimrc \u0646\u0627\u0645\u0639\u062A\u0628\u0631 \u0627\u0633\u062A\u061B \u0627\u0635\u0644\u0627\u062D \u0648 \u062F\u0648\u0628\u0627\u0631\u0647 \u062A\u0644\u0627\u0634 \u06A9\u0646\u06CC\u062F.", "read_error": "\u062E\u0648\u0627\u0646\u062F\u0646 .jimrc \u0645\u0645\u06A9\u0646 \u0646\u06CC\u0633\u062A.", "write_error": "\u0630\u062E\u06CC\u0631\u0647 .jimrc \u0645\u0645\u06A9\u0646 \u0646\u06CC\u0633\u062A\u061B \u062F\u0648\u0628\u0627\u0631\u0647 \u062A\u0644\u0627\u0634 \u06A9\u0646\u06CC\u062F.", "unavailable": "\u062F\u0631 \u0627\u06CC\u0646 \u0645\u062D\u06CC\u0637 \u062A\u0646\u0638\u06CC\u0645\u0627\u062A \u0630\u062E\u06CC\u0631\u0647 \u0646\u0645\u06CC\u200C\u0634\u0648\u0646\u062F.", "capture_hint": "Esc \u0644\u063A\u0648\u061B F2 \u0628\u0633\u062A\u0646" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "\u062A\u0645\u0631\u06A9\u0632 \u0648 \u0641\u0636\u0627\u06CC \u06A9\u0627\u0631", "footer_per_pane": "\u0647\u0631 \u0628\u062E\u0634 \u0648 \u0641\u0636\u0627\u06CC \u06A9\u0627\u0631", "footer_compact": "\u0641\u0634\u0631\u062F\u0647", "paths_git_root": "\u0631\u06CC\u0634\u0647 Git", "paths_absolute": "\u0645\u0633\u06CC\u0631 \u06A9\u0627\u0645\u0644" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "\u062A\u0646\u0638\u06CC\u0645\u0627\u062A \u0630\u062E\u06CC\u0631\u0647 \u0646\u0634\u062F", "save_failed_message": "\u0630\u062E\u06CC\u0631\u0647 ~/.jimrc \u0645\u0645\u06A9\u0646 \u0646\u0634\u062F." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "\u0641\u06CC\u0644\u062A\u0631 \u067E\u0631\u0648\u0646\u062F\u0647\u200C\u0647\u0627\u2026", "empty": "\u0628\u062F\u0648\u0646 \u0646\u062A\u06CC\u062C\u0647", "preview_label": "\u067E\u06CC\u0634\u200C\u0646\u0645\u0627\u06CC\u0634", "preview_loading": "\u062F\u0631 \u062D\u0627\u0644 \u0628\u0627\u0631\u06AF\u0630\u0627\u0631\u06CC \u067E\u06CC\u0634\u200C\u0646\u0645\u0627\u06CC\u0634\u2026", "preview_binary": "\u0641\u0627\u06CC\u0644 \u062F\u0648\u062F\u0648\u06CC\u06CC \u2014 \u067E\u06CC\u0634\u200C\u0646\u0645\u0627\u06CC\u0634 \u062F\u0631 \u062F\u0633\u062A\u0631\u0633 \u0646\u06CC\u0633\u062A", "preview_unavailable": "\u067E\u06CC\u0634\u200C\u0646\u0645\u0627\u06CC\u0634 \u062F\u0631 \u062F\u0633\u062A\u0631\u0633 \u0646\u06CC\u0633\u062A", "preview_truncated": "\u067E\u06CC\u0634\u200C\u0646\u0645\u0627\u06CC\u0634 \u06A9\u0648\u062A\u0627\u0647 \u0634\u062F\u0647", "preview_unsaved_buffer": "\u0630\u062E\u06CC\u0631\u0647\u200C\u0646\u0634\u062F\u0647\u061B Enter \u0628\u0627\u0632 \u0645\u06CC\u200C\u06A9\u0646\u062F" } };
var he = { "footer": { "mode": { "browse": "\u05E2\u05D9\u05D5\u05DF", "insert": "\u05D4\u05D5\u05E1\u05E4\u05D4", "normal": "\u05E8\u05D2\u05D9\u05DC", "preview": "\u05EA\u05E6\u05D5\u05D2\u05D4", "settings": "\u05D4\u05D2\u05D3\u05E8\u05D5\u05EA", "files": "\u05E7\u05D1\u05E6\u05D9\u05DD", "graft": "Graft", "history": "\u05D4\u05D9\u05E1\u05D8\u05D5\u05E8\u05D9\u05D4" }, "context": { "settings": "\u05D4\u05D2\u05D3\u05E8\u05D5\u05EA", "graft_empty": "\u05E4\u05EA\u05D7 \u05E7\u05D5\u05D1\u05E5 \u05DC\u05D1\u05D3\u05D9\u05E7\u05D4", "history_empty": "\u05E2\u05D3\u05D9\u05D9\u05DF \u05D0\u05D9\u05DF \u05E8\u05D0\u05D9\u05D5\u05EA Echo", "history_count": "\u05E8\u05D0\u05D9\u05D5\u05EA Echo: {count}" }, "command": { "invalid": "Command not recognized; type :help for help", "hints": { "tab_accept": "tab accept", "enter_run": "enter run", "esc_cancel": "esc cancel" }, "details": { "edit": "Open a file", "write": "Write the current file", "quit": "Quit jedit", "wq": "Write and quit", "ttd": "Observe a causal tick without moving canonical head", "strand": "Create, switch, or list copy-on-write strands", "braid": "View, preview, or admit braid candidates", "why": "Explain the last meaningful command", "help": "Show command help" } }, "hints": { "j_k_move": "j/k \u05D4\u05D6\u05D6", "enter_change": "enter \u05E9\u05E0\u05D4", "f2_close": "f2 \u05E1\u05D2\u05D5\u05E8", "esc_close": "esc \u05E1\u05D2\u05D5\u05E8", "j_k_scroll": "j/k \u05D2\u05DC\u05D5\u05DC", "f3_source": "f3 \u05DE\u05E7\u05D5\u05E8", "f3_preview": "f3 \u05EA\u05E6\u05D5\u05D2\u05D4", "text_input": "\u05E7\u05DC\u05D8 \u05D8\u05E7\u05E1\u05D8", "esc_normal": "esc \u05E8\u05D2\u05D9\u05DC", "ctrl_s_save": "ctrl+s \u05E9\u05DE\u05D5\u05E8", "ctrl_t_theme": "ctrl+t \u05E2\u05E8\u05DB\u05EA \u05E0\u05D5\u05E9\u05D0", "tab_focus": "tab \u05DE\u05D9\u05E7\u05D5\u05D3", "tab_indent": "tab \u05D4\u05D6\u05D7\u05D4", "ctrl_b_files": "ctrl+b \u05E7\u05D1\u05E6\u05D9\u05DD", "ctrl_g_graft": "ctrl+g graft", "ctrl_h_history": "ctrl+h \u05D4\u05D9\u05E1\u05D8\u05D5\u05E8\u05D9\u05D4", "enter_open": "enter \u05E4\u05EA\u05D9\u05D7\u05D4 / \u05D4\u05E8\u05D7\u05D1\u05D4", "backspace_up": "backspace \u05DC\u05DE\u05E2\u05DC\u05D4", "ctrl_b_close": "ctrl+b \u05E1\u05D2\u05D5\u05E8", "enter_jump": "enter \u05E7\u05E4\u05D5\u05E5", "r_refresh": "r \u05E8\u05E2\u05E0\u05DF", "ctrl_g_close": "ctrl+g \u05E1\u05D2\u05D5\u05E8", "ctrl_h_close": "ctrl+h \u05E1\u05D2\u05D5\u05E8", "i_insert": "i \u05D4\u05D5\u05E1\u05E3", "o_open_line": "o \u05E4\u05EA\u05D7 \u05E9\u05D5\u05E8\u05D4", "cc_line": "cc \u05E9\u05D5\u05E8\u05D4", "cw_word": "cw \u05DE\u05D9\u05DC\u05D4", "ce_word_end": "ce \u05E1\u05D5\u05E3 \u05DE\u05D9\u05DC\u05D4", "c0_start": "c0 \u05D4\u05EA\u05D7\u05DC\u05D4", "c_end": "c$ \u05E1\u05D5\u05E3", "dd_line": "dd \u05E9\u05D5\u05E8\u05D4", "dw_word": "dw \u05DE\u05D9\u05DC\u05D4", "de_word_end": "de \u05E1\u05D5\u05E3 \u05DE\u05D9\u05DC\u05D4", "d0_start": "d0 \u05D4\u05EA\u05D7\u05DC\u05D4", "d_end": "d$ \u05E1\u05D5\u05E3", "yy_line": "yy \u05E9\u05D5\u05E8\u05D4", "yw_word": "yw \u05DE\u05D9\u05DC\u05D4", "ye_word_end": "ye \u05E1\u05D5\u05E3 \u05DE\u05D9\u05DC\u05D4", "y0_start": "y0 \u05D4\u05EA\u05D7\u05DC\u05D4", "y_end": "y$ \u05E1\u05D5\u05E3", "gg_top": "gg \u05DC\u05DE\u05E2\u05DC\u05D4", "esc_cancel": "esc \u05D1\u05D8\u05DC", "type_filter": "\u05D4\u05E7\u05DC\u05D3\u05EA \u05E1\u05D9\u05E0\u05D5\u05DF", "arrows_select": "\u2191/\u2193 \u05D1\u05D7\u05D9\u05E8\u05D4", "slash_filter": "/ \u05E1\u05D9\u05E0\u05D5\u05DF" }, "evidence": { "head": "\u05E8\u05D0\u05E9", "tick": "\u05D8\u05D9\u05E7", "anchor": "\u05E2\u05D5\u05D2\u05DF", "coverage": "\u05DB\u05D9\u05E1\u05D5\u05D9", "complete": "\u05DE\u05DC\u05D0", "partial": "\u05D7\u05DC\u05E7\u05D9", "unavailable": "\u05DC\u05D0 \u05D6\u05DE\u05D9\u05DF" }, "status": { "nav": "\u05E0\u05D9\u05D5\u05D5\u05D8", "filter": "\u05E1\u05D9\u05E0\u05D5\u05DF", "read_only": "\u05DC\u05E7\u05E8\u05D9\u05D0\u05D4 \u05D1\u05DC\u05D1\u05D3", "modified": "\u05E9\u05D5\u05E0\u05D4", "modified_count": "{count} \u05E9\u05D5\u05E0\u05D5", "pending_count": "{count} \u05D1\u05D4\u05DE\u05EA\u05E0\u05D4", "buffer_count": "{count} \u05DE\u05D0\u05D2\u05E8\u05D9\u05DD", "loading": "\u05D1\u05D8\u05E2\u05D9\u05E0\u05D4" } }, "history": { "title": "\u05D4\u05D9\u05E1\u05D8\u05D5\u05E8\u05D9\u05D9\u05EA Echo", "empty": "\u05E2\u05D3\u05D9\u05D9\u05DF \u05D0\u05D9\u05DF \u05E8\u05D0\u05D9\u05D5\u05EA Echo", "header": "#   tick  \u05E1\u05D5\u05D2         \u05DE\u05E6\u05D1        \u05E8\u05D0\u05D9\u05D4         \u05E1\u05D9\u05DB\u05D5\u05DD" }, "startupFileModal": { "title": "Open file", "current_directory": "Current directory", "empty": "No files in this directory" }, "settings": { "sections": { "appearance": "Appearance", "editor": "Editor", "runtime": "Runtime", "keybindings": "\u05E7\u05D9\u05E6\u05D5\u05E8\u05D9 \u05DE\u05E7\u05E9\u05D9\u05DD" }, "rows": { "theme": { "label": "Theme", "description": "Switch between installed data-driven themes." }, "theme_mode": { "label": "Light/dark", "description": "Switch the current theme to its light or dark companion." }, "footer": { "label": "Footer", "description": "Show mode, focus, and command hints at the bottom edge." }, "markdown_preview": { "label": "Markdown preview", "description": "Switch the active Markdown buffer between source and preview." }, "diagnostics": { "label": "Diagnostics", "description": "Inspect Graft, parser, and Colorful runtime wiring." }, "line_numbers": { "label": "Line numbers", "description": "Switch between absolute and cursor-relative editor line numbers." }, "gutter_dimmed": { "label": "Dim gutter", "description": "Use the theme dimmed gutter token set." }, "causal_gutter_basis": { "label": "Causal markers", "description": "Choose the causal basis used by gutter change markers." }, "footer_layout": { "label": "\u05E4\u05E8\u05D9\u05E1\u05EA \u05E9\u05D5\u05E8\u05EA \u05DE\u05E6\u05D1", "description": "{layout} \xB7 ~/.jimrc" }, "filepaths": { "label": "\u05E0\u05EA\u05D9\u05D1\u05D9 \u05E7\u05D1\u05E6\u05D9\u05DD", "description": "{style} \xB7 ~/.jimrc" }, "leader": { "label": "Leader", "description": "Enter \u05DC\u05E9\u05D9\u05E0\u05D5\u05D9; \u05E9\u05DE\u05D9\u05E8\u05D4 \u05D1\u05BE~/.jimrc.", "capture": "\u05DC\u05D7\u05E6\u05D5 \u05E2\u05DC \u05DE\u05E7\u05E9; Esc \u05DC\u05D1\u05D9\u05D8\u05D5\u05DC.", "capturing_value": "\u05DC\u05D7\u05E6\u05D5 \u05E2\u05DC \u05DE\u05E7\u05E9", "space": "\u05E8\u05D5\u05D5\u05D7", "backslash": "\u05DC\u05D5\u05DB\u05E1\u05DF \u05D4\u05E4\u05D5\u05DA", "invalid_key": "\u05EA\u05D5 \u05D0\u05D7\u05D3 \u05D4\u05E0\u05D9\u05EA\u05DF \u05DC\u05D4\u05D3\u05E4\u05E1\u05D4; Esc \u05DC\u05D1\u05D9\u05D8\u05D5\u05DC.", "invalid": ".jimrc \u05D0\u05D9\u05E0\u05D5 \u05EA\u05E7\u05D9\u05DF; \u05EA\u05E7\u05E0\u05D5 \u05D5\u05E0\u05E1\u05D5 \u05E9\u05D5\u05D1.", "read_error": "\u05DC\u05D0 \u05E0\u05D9\u05EA\u05DF \u05DC\u05E7\u05E8\u05D5\u05D0 \u05D0\u05EA .jimrc.", "write_error": "\u05DC\u05D0 \u05E0\u05D9\u05EA\u05DF \u05DC\u05E9\u05DE\u05D5\u05E8 \u05D0\u05EA .jimrc; \u05E0\u05E1\u05D5 \u05E9\u05D5\u05D1.", "unavailable": "\u05DC\u05D0 \u05E0\u05D9\u05EA\u05DF \u05DC\u05E9\u05DE\u05D5\u05E8 \u05D4\u05D2\u05D3\u05E8\u05D5\u05EA \u05D1\u05E1\u05D1\u05D9\u05D1\u05D4 \u05D6\u05D5.", "capture_hint": "Esc \u05DC\u05D1\u05D9\u05D8\u05D5\u05DC; F2 \u05DC\u05E1\u05D2\u05D9\u05E8\u05D4" } }, "values": { "on": "On", "off": "Off", "theme_mode_dark": "Dark", "theme_mode_light": "Light", "line_numbers_absolute": "Absolute", "line_numbers_relative": "Relative", "source": "Source", "preview": "Preview", "current": "Current", "open": "Open", "causal_gutter_last_save": "Last save", "causal_gutter_import": "Import", "causal_gutter_selected_checkpoint": "Selected checkpoint", "causal_gutter_selected_tick": "Selected tick", "footer_focused": "\u05DE\u05D9\u05E7\u05D5\u05D3 \u05D5\u05E1\u05D1\u05D9\u05D1\u05EA \u05E2\u05D1\u05D5\u05D3\u05D4", "footer_per_pane": "\u05DC\u05E4\u05D9 \u05D7\u05DC\u05D5\u05E0\u05D9\u05EA \u05D5\u05E1\u05D1\u05D9\u05D1\u05D4", "footer_compact": "\u05E7\u05D5\u05DE\u05E4\u05E7\u05D8\u05D9", "paths_git_root": "\u05E9\u05D5\u05E8\u05E9 Git", "paths_absolute": "\u05E0\u05EA\u05D9\u05D1\u05D9\u05DD \u05DE\u05DC\u05D0\u05D9\u05DD" }, "toast": { "changed_title": "Settings changed", "save_failed_title": "\u05D4\u05D4\u05D2\u05D3\u05E8\u05D5\u05EA \u05DC\u05D0 \u05E0\u05E9\u05DE\u05E8\u05D5", "save_failed_message": "\u05DC\u05D0 \u05E0\u05D9\u05EA\u05DF \u05DC\u05E9\u05DE\u05D5\u05E8 \u05D0\u05EA ~/.jimrc." } }, "worldline": { "title": "Worldlines", "empty": "No worldlines yet", "header": "kind      name           basis          head  delta     conflict" }, "why": { "range_obstructed_title": "Why range obstructed" }, "fileExplorer": { "placeholder": "\u05E1\u05D9\u05E0\u05D5\u05DF \u05E7\u05D1\u05E6\u05D9\u05DD\u2026", "empty": "\u05D0\u05D9\u05DF \u05D4\u05EA\u05D0\u05DE\u05D5\u05EA", "preview_label": "\u05EA\u05E6\u05D5\u05D2\u05D4 \u05DE\u05E7\u05D3\u05D9\u05DE\u05D4", "preview_loading": "\u05D8\u05D5\u05E2\u05DF \u05EA\u05E6\u05D5\u05D2\u05D4 \u05DE\u05E7\u05D3\u05D9\u05DE\u05D4\u2026", "preview_binary": "\u05E7\u05D5\u05D1\u05E5 \u05D1\u05D9\u05E0\u05D0\u05E8\u05D9 \u2014 \u05D0\u05D9\u05DF \u05EA\u05E6\u05D5\u05D2\u05D4 \u05DE\u05E7\u05D3\u05D9\u05DE\u05D4", "preview_unavailable": "\u05EA\u05E6\u05D5\u05D2\u05D4 \u05DE\u05E7\u05D3\u05D9\u05DE\u05D4 \u05D0\u05D9\u05E0\u05D4 \u05D6\u05DE\u05D9\u05E0\u05D4", "preview_truncated": "\u05EA\u05E6\u05D5\u05D2\u05D4 \u05DE\u05E7\u05D3\u05D9\u05DE\u05D4 \u05DE\u05E7\u05D5\u05E6\u05E8\u05EA", "preview_unsaved_buffer": "\u05E9\u05D9\u05E0\u05D5\u05D9\u05D9\u05DD \u05DC\u05D0 \u05E9\u05DE\u05D5\u05E8\u05D9\u05DD; Enter \u05E4\u05D5\u05EA\u05D7" } };
var me = { "footer": { "mode": { "browse": "esworb", "insert": "tresni", "normal": "lamron", "preview": "weiverp", "settings": "sgnittes", "files": "selif", "graft": "tfarg", "history": "yrotsih" }, "context": { "settings": "sgnittes", "graft_empty": "ti tcepsni ot elif a nepo", "history_empty": "tey ecnedive ohcE on", "history_count": "{count} :ecnedive ohcE" }, "command": { "invalid": "pleh rof pleh: epyt ;dezingocer ton dnammoC", "hints": { "tab_accept": "tpecca bat", "enter_run": "nur retne", "esc_cancel": "lecnac cse" }, "details": { "edit": "elif a nepO", "write": "elif tnerruc eht etirW", "quit": "tidej tiuQ", "wq": "tiuq dna etirW", "ttd": "daeh lacinonac gnivom tuohtiw kcit lasuac a evresbO", "strand": "sdnarts etirw-no-ypoc tsil ro ,hctiws ,etaerC", "braid": "setadidnac diarb timda ro ,weiverp ,weiV", "why": "dnammoc lufgninaem tsal eht nialpxE", "help": "pleh dnammoc wohS" } }, "hints": { "j_k_move": "evom k/j", "enter_change": "egnahc retne", "f2_close": "esolc 2f", "esc_close": "esolc cse", "j_k_scroll": "llorcs k/j", "f3_source": "ecruos 3f", "f3_preview": "weiverp 3f", "text_input": "tupni txet", "esc_normal": "lamron cse", "ctrl_s_save": "evas s+lrtc", "ctrl_t_theme": "emeht t+lrtc", "tab_focus": "sucof bat", "tab_indent": "tnedni bat", "ctrl_b_files": "selif b+lrtc", "ctrl_g_graft": "tfarg g+lrtc", "ctrl_h_history": "yrotsih h+lrtc", "enter_open": "elggot / nepo retne", "backspace_up": "pu ecapskcab", "ctrl_b_close": "esolc b+lrtc", "enter_jump": "pmuj retne", "r_refresh": "hserfer r", "ctrl_g_close": "esolc g+lrtc", "ctrl_h_close": "esolc h+lrtc", "i_insert": "tresni i", "o_open_line": "enil nepo o", "cc_line": "enil cc", "cw_word": "drow wc", "ce_word_end": "dne-drow ec", "c0_start": "trats 0c", "c_end": "dne $c", "dd_line": "enil dd", "dw_word": "drow wd", "de_word_end": "dne-drow ed", "d0_start": "trats 0d", "d_end": "dne $d", "yy_line": "enil yy", "yw_word": "drow wy", "ye_word_end": "dne-drow ey", "y0_start": "trats 0y", "y_end": "dne $y", "gg_top": "pot gg", "esc_cancel": "lecnac cse", "type_filter": "retlif epyt", "arrows_select": "tceles \u2193/\u2191", "slash_filter": "retlif /" }, "evidence": { "head": "daeh", "tick": "kcit", "anchor": "rohcna", "coverage": "egarevoc", "complete": "etelpmoc", "partial": "laitrap", "unavailable": "elbaliavanu" }, "status": { "nav": "van", "filter": "retlif", "read_only": "ylno-daer", "modified": "deifidom", "modified_count": "deifidom {count}", "pending_count": "gnidnep {count}", "buffer_count": "sreffub {count}", "loading": "gnidaol" } }, "history": { "title": "yrotsiH ohcE", "empty": "tey ecnedive ohcE oN", "header": "yrammus       ecnedive       sutats        dnik  kcit   #" }, "startupFileModal": { "title": "elif nepO", "current_directory": "yrotcerid tnerruC", "empty": "yrotcerid siht ni selif oN" }, "settings": { "sections": { "appearance": "ecnaraeppA", "editor": "rotidE", "runtime": "emitnuR", "keybindings": "sgnidnibyeK" }, "rows": { "theme": { "label": "emehT", "description": ".semeht nevird-atad dellatsni neewteb hctiwS" }, "theme_mode": { "label": "krad/thgiL", "description": ".noinapmoc krad ro thgil sti ot emeht tnerruc eht hctiwS" }, "footer": { "label": "retooF", "description": ".egde mottob eht ta stnih dnammoc dna ,sucof ,edom wohS" }, "markdown_preview": { "label": "weiverp nwodkraM", "description": ".weiverp dna ecruos neewteb reffub nwodkraM evitca eht hctiwS" }, "diagnostics": { "label": "scitsongaiD", "description": ".gniriw emitnur lufroloC dna ,resrap ,tfarG tcepsnI" }, "line_numbers": { "label": "srebmun eniL", "description": ".srebmun enil rotide evitaler-rosruc dna etulosba neewteb hctiwS" }, "gutter_dimmed": { "label": "rettug miD", "description": ".tes nekot rettug demmid emeht eht esU" }, "causal_gutter_basis": { "label": "srekram lasuaC", "description": ".srekram egnahc rettug yb desu sisab lasuac eht esoohC" }, "footer_layout": { "label": "tuoyal retooF", "description": "crmij./~ \xB7 {layout}" }, "filepaths": { "label": "shtapeliF", "description": "crmij./~ \xB7 {style}" }, "leader": { "label": "redaeL", "description": ".crmij./~ ni devas ;egnahc ot retnE", "capture": ".slecnac csE ;yek eno sserP", "capturing_value": "yek a sserP", "space": "ecapS", "backslash": "hsalskcaB", "invalid_key": ".slecnac csE ;yek elbatnirp eno esU", "invalid": ".yrter dna ti xif ;dilavni si crmij.", "read_error": ".crmij. daer ton dluoC", "write_error": ".yrter ;crmij. evas ton dluoC", "unavailable": ".tsoh siht ni devas eb tonnac sgnitteS", "capture_hint": "sesolc 2F ;slecnac csE" } }, "values": { "on": "nO", "off": "ffO", "theme_mode_dark": "kraD", "theme_mode_light": "thgiL", "line_numbers_absolute": "etulosbA", "line_numbers_relative": "evitaleR", "source": "ecruoS", "preview": "weiverP", "current": "tnerruC", "open": "nepO", "causal_gutter_last_save": "evas tsaL", "causal_gutter_import": "tropmI", "causal_gutter_selected_checkpoint": "tniopkcehc detceleS", "causal_gutter_selected_tick": "kcit detceleS", "footer_focused": "ecapskrow + desucoF", "footer_per_pane": "ecapskrow + enap-reP", "footer_compact": "tcapmoC", "paths_git_root": "toor tiG", "paths_absolute": "deifilauq ylluF" }, "toast": { "changed_title": "degnahc sgnitteS", "save_failed_title": "devas ton sgnitteS", "save_failed_message": ".degnahcnu si gnittes ehT .snoissimrep dna NOSJ sti kcehC .crmij./~ evas ton dluoC" } }, "worldline": { "title": "senildlroW", "empty": "tey senildlrow oN", "header": "tcilfnoc     atled  daeh          sisab           eman      dnik" }, "why": { "range_obstructed_title": "detcurtsbo egnar yhW" }, "fileExplorer": { "placeholder": "\u2026selif retliF", "empty": "sehctam oN", "preview_label": "weiverP", "preview_loading": "\u2026weiverp gnidaoL", "preview_binary": "elbaliavanu weiverp \u2014 elif yraniB", "preview_unavailable": "elbaliavanu weiverP", "preview_truncated": "detacnurt weiverP", "preview_unsaved_buffer": "meht snepo retnE ;segnahc devasnU" } };
var locales = ["en", "fr", "it", "de", "es", "ko", "ja", "zh-Hans", "pt-BR", "ru", "ar", "id", "tr", "hi", "nl", "pl", "vi", "th", "fa", "he", "me"];
var localeMetadata = {
  en: { label: "English", direction: "ltr" },
  fr: { label: "Fran\xE7ais", direction: "ltr" },
  it: { label: "Italiano", direction: "ltr" },
  de: { label: "Deutsch", direction: "ltr" },
  es: { label: "Espa\xF1ol", direction: "ltr" },
  ko: { label: "\uD55C\uAD6D\uC5B4", direction: "ltr" },
  ja: { label: "\u65E5\u672C\u8A9E", direction: "ltr" },
  "zh-Hans": { label: "\u7B80\u4F53\u4E2D\u6587", direction: "ltr" },
  "pt-BR": { label: "Portugu\xEAs (Brasil)", direction: "ltr" },
  ru: { label: "\u0420\u0443\u0441\u0441\u043A\u0438\u0439", direction: "ltr" },
  ar: { label: "\u0627\u0644\u0639\u0631\u0628\u064A\u0629", direction: "rtl" },
  id: { label: "Bahasa Indonesia", direction: "ltr" },
  tr: { label: "T\xFCrk\xE7e", direction: "ltr" },
  hi: { label: "\u0939\u093F\u0928\u094D\u0926\u0940", direction: "ltr" },
  nl: { label: "Nederlands", direction: "ltr" },
  pl: { label: "Polski", direction: "ltr" },
  vi: { label: "Ti\u1EBFng Vi\u1EC7t", direction: "ltr" },
  th: { label: "\u0E44\u0E17\u0E22", direction: "ltr" },
  fa: { label: "\u0641\u0627\u0631\u0633\u06CC", direction: "rtl" },
  he: { label: "\u05E2\u05D1\u05E8\u05D9\u05EA", direction: "rtl" },
  me: { label: "Mirror English", direction: "rtl" }
};
var catalogs = {
  en,
  fr,
  it,
  de,
  es,
  ko,
  ja,
  "zh-Hans": zhHans,
  "pt-BR": ptBR,
  ru,
  ar,
  id,
  tr,
  hi,
  nl,
  pl,
  vi,
  th,
  fa,
  he,
  me
};

// src/adapters/bijou-i18n-adapter.ts
var DEFAULT_LOCALE = "en";
var LOCALE_OPTIONS = locales.map((locale) => ({
  locale,
  label: localeMetadata[locale].label,
  direction: localeMetadata[locale].direction
}));
var BijouI18nAdapter = class _BijouI18nAdapter {
  _locale;
  _direction;
  _catalog;
  constructor(locale = DEFAULT_LOCALE) {
    const resolved = resolveLocale(locale);
    this._locale = resolved;
    this._direction = localeMetadata[resolved].direction;
    this._catalog = catalogs[resolved];
  }
  get locale() {
    return this._locale;
  }
  get localeLabel() {
    return localeMetadata[this._locale].label;
  }
  get direction() {
    return this._direction;
  }
  get locales() {
    return LOCALE_OPTIONS;
  }
  t(path, values) {
    const translation = resolveTranslation(this._catalog, path);
    return translation == null ? path : interpolateTranslation(translation, values);
  }
  setLocale(locale) {
    this._locale = resolveLocale(locale);
    this._direction = localeMetadata[this._locale].direction;
    this._catalog = catalogs[this._locale];
  }
  withLocale(locale) {
    return new _BijouI18nAdapter(locale);
  }
};
function isTranslationNode(value) {
  if (typeof value === "string") {
    return true;
  }
  return isTranslationObject(value) && Object.values(value).every(isTranslationNode);
}
function isTranslationRecord(value) {
  return value != null && typeof value === "object";
}
function isTranslationObject(value) {
  return isTranslationRecord(value) && !Array.isArray(value);
}
function resolveTranslation(catalog, path) {
  let current = catalog;
  for (const key of path.split(".")) {
    const next = translationChild(current, key);
    if (next == null) {
      return void 0;
    }
    current = next;
  }
  return typeof current === "string" ? current : void 0;
}
function translationChild(current, key) {
  if (!isTranslationRecord(current) || !Object.prototype.hasOwnProperty.call(current, key)) {
    return void 0;
  }
  const next = current[key];
  return next == null || !isTranslationNode(next) ? void 0 : next;
}
function interpolateTranslation(template, values) {
  let result = template;
  for (const [key, value] of Object.entries(values ?? {})) {
    result = result.replace(`{${key}}`, String(value));
  }
  return result;
}
function resolveLocale(value) {
  return isLocale(value) ? value : DEFAULT_LOCALE;
}
function isLocale(value) {
  return Object.prototype.hasOwnProperty.call(catalogs, value) && Object.prototype.hasOwnProperty.call(localeMetadata, value);
}

// src/adapters/web/web-echo-host.ts
var encoder2 = new TextEncoder();
var decoder = new TextDecoder();
function computeLines(text) {
  const parts = text.split("\n");
  const out = [];
  let byteOffset = 0;
  for (let i = 0; i < parts.length; i += 1) {
    const lineText = parts[i] ?? "";
    const lineBytes = encoder2.encode(lineText).byteLength;
    out.push({
      lineNumber: i + 1,
      startByte: byteOffset,
      endByte: byteOffset + lineBytes,
      text: lineText
    });
    byteOffset += lineBytes + 1;
  }
  return out;
}
function missingBufferOutcome(bufferId) {
  return {
    kind: EchoTextHostOutcomeKinds.Obstructed,
    code: "missing-buffer",
    message: `Unknown buffer ${bufferId}`
  };
}
async function handleOpenBuffer(store, request) {
  const seq = store.nextSeq();
  const bufferId = store.idByKey.get(request.bufferKey) ?? `web-buf-${seq}`;
  const state = {
    bufferId,
    bufferKey: request.bufferKey,
    projectionPath: request.projectionPath,
    text: request.initialText,
    headId: `head-${seq}`,
    version: 1,
    tick: seq
  };
  store.byId.set(bufferId, state);
  store.idByKey.set(request.bufferKey, bufferId);
  return {
    kind: EchoTextHostOutcomeKinds.Opened,
    bufferId,
    bufferKey: state.bufferKey,
    projectionPath: state.projectionPath,
    headId: state.headId,
    rootNodeId: null,
    byteLength: encoder2.encode(state.text).byteLength,
    lineCount: state.text.split("\n").length,
    bufferVersion: state.version,
    importAnchor: { headId: state.headId, hostBasis: request.hostBasis }
  };
}
async function handleReplaceRange(store, request) {
  const state = store.byId.get(request.bufferId);
  if (!state) return missingBufferOutcome(request.bufferId);
  const seq = store.nextSeq();
  const bytes = encoder2.encode(state.text);
  const start = Math.max(0, Math.min(bytes.length, request.startByte));
  const end = Math.max(start, Math.min(bytes.length, request.endByte));
  state.text = `${decoder.decode(bytes.subarray(0, start))}${request.insertText}${decoder.decode(bytes.subarray(end))}`;
  state.version += 1;
  state.tick = seq;
  state.headId = `head-${seq}`;
  store.onBufferChanged?.(state.projectionPath, state.text);
  return {
    kind: EchoTextHostOutcomeKinds.Applied,
    bufferId: state.bufferId,
    bufferKey: state.bufferKey,
    projectionPath: state.projectionPath,
    headId: state.headId,
    rootNodeId: null,
    byteLength: encoder2.encode(state.text).byteLength,
    lineCount: state.text.split("\n").length,
    bufferVersion: state.version,
    receiptId: `web-rcpt-${seq}`,
    admittedTickId: `web-tick-${seq}`
  };
}
async function handleDeclareCheckpoint(store, request) {
  const state = store.byId.get(request.bufferId);
  if (!state) return missingBufferOutcome(request.bufferId);
  const seq = store.nextSeq();
  const byteLength = encoder2.encode(state.text).byteLength;
  return {
    kind: EchoTextHostOutcomeKinds.CheckpointDeclared,
    bufferId: state.bufferId,
    bufferKey: state.bufferKey,
    projectionPath: state.projectionPath,
    headId: state.headId,
    rootNodeId: null,
    byteLength,
    lineCount: state.text.split("\n").length,
    bufferVersion: state.version,
    checkpointId: `web-ckpt-${seq}`,
    basisHeadId: request.basisHeadId,
    basisByteLength: byteLength,
    reason: request.reason,
    receiptId: `web-rcpt-${seq}`,
    admittedTickId: `web-tick-${seq}`
  };
}
async function handleObserveWindow(store, request) {
  const state = store.byId.get(request.bufferId);
  if (!state) return missingBufferOutcome(request.bufferId);
  const bytes = encoder2.encode(state.text);
  const startByte = Math.max(0, Math.min(bytes.length, request.startByte));
  const endByte = Math.max(startByte, Math.min(bytes.length, request.endByte, startByte + request.maxBytes));
  const sliceText = decoder.decode(bytes.subarray(startByte, endByte));
  return {
    kind: EchoTextHostOutcomeKinds.Observed,
    worldlineId: "web-worldline",
    readingId: `web-read-${state.tick}`,
    observerPlanId: "web-observer",
    packageArtifactHash: "web-echo",
    bufferId: state.bufferId,
    basisHeadId: state.headId,
    rootNodeId: null,
    byteLength: bytes.byteLength,
    lineCount: state.text.split("\n").length,
    startByte,
    endByte,
    text: sliceText,
    lines: computeLines(sliceText),
    support: [],
    resolvedWorldlineTick: state.tick,
    commitHash: state.headId
  };
}
function createWebEchoHost(onBufferChanged) {
  let seq = 0;
  const store = {
    byId: /* @__PURE__ */ new Map(),
    idByKey: /* @__PURE__ */ new Map(),
    nextSeq: () => {
      seq += 1;
      return seq;
    },
    onBufferChanged
  };
  return {
    openBuffer: (request) => handleOpenBuffer(store, request),
    replaceRange: (request) => handleReplaceRange(store, request),
    declareCheckpoint: (request) => handleDeclareCheckpoint(store, request),
    observeWindow: (request) => handleObserveWindow(store, request)
  };
}

// src/adapters/web/web-workspace-deps.ts
function createWebFooterPreferences() {
  let layout = FOOTER_LAYOUT.Focused;
  let filepathStyle = FILEPATH_STYLE.GitRoot;
  return {
    loadLayout: () => layout,
    saveLayout: (next) => {
      layout = next;
      return { ok: true };
    },
    loadFilepaths: () => filepathStyle,
    saveFilepaths: (next) => {
      filepathStyle = next;
      return { ok: true };
    }
  };
}
function createWebGraftAdapters() {
  return {
    graftDiagnostics: {
      loadDiagnostics: async () => ({
        title: "Web Runtime",
        summary: "Running in browser via @flyingrobots/bijou-web",
        rows: [{ label: "Echo Host", value: "in-memory TS", status: GRAFT_DIAGNOSTIC_STATUS.Ok }]
      }),
      failedDiagnostics: (req) => ({ title: "Web Runtime", summary: req.message, rows: [] })
    },
    graftSession: {
      loadGraftInfo: async (req) => ({
        path: req.filePath,
        relativePath: req.filePath,
        dirty: req.dirty,
        projectionSource: GraftProjectionSources.LiveBuffer,
        projectionPosture: GraftProjectionPostures.Current,
        outlineItems: [],
        changeLines: [],
        edictCoreProjection: { state: GraftProjectionSlotStates.NotRequested, summaryLines: [] },
        echoTargetIrProjection: { state: GraftProjectionSlotStates.NotRequested, summaryLines: [] }
      }),
      failedGraftInfo: (req) => ({
        path: req.filePath,
        relativePath: req.filePath,
        dirty: req.dirty,
        projectionSource: GraftProjectionSources.Unavailable,
        projectionPosture: GraftProjectionPostures.Unavailable,
        outlineItems: [],
        changeLines: [],
        error: req.message
      }),
      closeConnection: async () => {
      }
    }
  };
}
function createWebProfiler(nowMs) {
  return {
    nowMs,
    memoryUsage: () => ({
      rssBytes: 0,
      heapUsedBytes: 0,
      heapTotalBytes: 0,
      externalBytes: 0,
      arrayBuffersBytes: 0
    }),
    beginTrace: async () => ({
      filePath: "web-memory",
      append: async () => {
      },
      close: async () => {
      }
    }),
    appendTraceFrame: async () => {
    },
    endTrace: async () => {
    }
  };
}
function buildInitialWebModel(options, footerPreferences, nowMs) {
  return {
    gitRoot: options.initialWorkingDirectory,
    entries: options.fsBundle.fileSystem.loadEntries(options.initialWorkingDirectory),
    searchRoot: options.initialWorkingDirectory,
    jeditTheme: resolveInitialJeditTheme(void 0),
    i18n: new BijouI18nAdapter(),
    nowMs: nowMs(),
    footerLayout: footerPreferences.loadLayout(),
    filepathStyle: footerPreferences.loadFilepaths()
  };
}
function createWebJimSettings() {
  let leaderKey = LeaderKey.Default;
  return {
    load: () => ({ leaderKey }),
    saveLeader: (next) => {
      leaderKey = next;
      return void 0;
    }
  };
}
function createWebWorkspaceDependencies(options) {
  const nowMs = () => Date.now();
  const footerPreferences = createWebFooterPreferences();
  const { graftDiagnostics, graftSession } = createWebGraftAdapters();
  const highlighter = {
    highlight: async (input) => ({ path: input.path, partial: false, spans: [] }),
    highlightPreview: async (input) => ({ path: input.path, partial: false, spans: [] })
  };
  return {
    footerPreferences,
    jimSettings: createWebJimSettings(),
    filePreviewSource: options.fsBundle.filePreviewSource,
    initialColumns: options.initialColumns,
    initialRows: options.initialRows,
    initialWorkingDirectory: options.initialWorkingDirectory,
    fileSystem: options.fsBundle.fileSystem,
    editorFile: options.fsBundle.editorFile,
    graftDiagnostics,
    productionTextSession: createWorkspaceProductionTextSession(createWebEchoHost(options.onBufferChanged)),
    graftSession,
    sourceHighlighter: highlighter,
    previewHighlighter: highlighter,
    profiler: createWebProfiler(nowMs),
    profileOnStartup: false,
    initialModel: buildInitialWebModel(options, footerPreferences, nowMs),
    nowMs,
    createTimeTickCmd: createWorkspaceTimeTickCmd,
    createNotificationTickCmd: createWorkspaceNotificationTickCmd,
    createDrawerAnimationCmd: createWorkspaceDrawerAnimationCmd,
    createStartupFileDrawerAnimationCmd
  };
}

// src/web/mount-jim-browser.ts
var CELL_W = 8.4;
var CELL_H = 17;
var KEY_MAP = {
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
  Enter: "enter",
  Escape: "escape",
  Backspace: "backspace",
  Delete: "delete",
  Tab: "tab",
  Home: "home",
  End: "end",
  PageUp: "pageup",
  PageDown: "pagedown"
};
function toCssColor(color2, fallback) {
  if (typeof color2 === "string") return color2;
  if (color2 && typeof color2 === "object" && "hex" in color2) {
    return String(color2.hex);
  }
  return fallback;
}
function drawSurfaceCell(ctx, cell, col, row) {
  const x = col * CELL_W;
  const y = row * CELL_H;
  const bg = toCssColor(cell.bg);
  if (bg) {
    ctx.fillStyle = bg;
    ctx.fillRect(x, y, CELL_W + 0.5, CELL_H + 0.5);
  }
  if (!cell.empty && cell.char && cell.char !== " ") {
    ctx.fillStyle = toCssColor(cell.fg, "#e2e8f0") ?? "#e2e8f0";
    ctx.fillText(cell.char, x, y + 2);
  }
}
function sizeCanvasToSurface(canvas, surface, dpr) {
  const targetW = Math.max(1, Math.floor(surface.width * CELL_W * dpr));
  const targetH = Math.max(1, Math.floor(surface.height * CELL_H * dpr));
  if (canvas.width !== targetW || canvas.height !== targetH) {
    canvas.width = targetW;
    canvas.height = targetH;
  }
}
function renderSurfaceToCanvas(surface, canvas) {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  sizeCanvasToSurface(canvas, surface, dpr);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = "#070a12";
  ctx.fillRect(0, 0, surface.width * CELL_W, surface.height * CELL_H);
  ctx.textBaseline = "top";
  ctx.font = '13px "JetBrains Mono", "SF Mono", ui-monospace, monospace';
  for (let row = 0; row < surface.height; row += 1) {
    for (let col = 0; col < surface.width; col += 1) {
      drawSurfaceCell(ctx, surface.get(col, row), col, row);
    }
  }
}
function mapDomKey(event) {
  const mapped = KEY_MAP[event.key];
  const key = mapped ?? (event.key.length === 1 ? event.key : event.key.toLowerCase());
  return { type: "key", key, ctrl: event.ctrlKey, alt: event.altKey, shift: event.shiftKey };
}
function createPulseController(isStopped) {
  const listeners = /* @__PURE__ */ new Set();
  let rafId = 0;
  let lastFrameMs = performance.now();
  const step = (now) => {
    if (isStopped()) return;
    const dt = Math.min(0.1, Math.max(0, (now - lastFrameMs) / 1e3));
    lastFrameMs = now;
    for (const listener of listeners) listener(dt);
    rafId = listeners.size > 0 ? window.requestAnimationFrame(step) : 0;
  };
  const capabilities = {
    onPulse(cb) {
      listeners.add(cb);
      if (!rafId && !isStopped()) {
        lastFrameMs = performance.now();
        rafId = window.requestAnimationFrame(step);
      }
      return { dispose: () => listeners.delete(cb) };
    },
    sleep: (ms) => new Promise((resolve) => window.setTimeout(resolve, ms))
  };
  return {
    capabilities,
    dispose() {
      listeners.clear();
      if (rafId) {
        window.cancelAnimationFrame(rafId);
        rafId = 0;
      }
    }
  };
}
function createCanvasElement(container) {
  const canvas = document.createElement("canvas");
  canvas.style.width = "100%";
  canvas.style.height = "100%";
  canvas.style.display = "block";
  canvas.tabIndex = 0;
  container.replaceChildren(canvas);
  return canvas;
}
function isSurfaceView(view) {
  return typeof view === "object" && view !== null && "width" in view && "height" in view && "get" in view;
}
function createRuntimeDriver(runtime, canvas) {
  let [model, cmds] = runtime.init();
  let stopped = false;
  const pulse = createPulseController(() => stopped);
  const paint = () => {
    if (stopped) return;
    const view = runtime.view(model);
    if (isSurfaceView(view)) renderSurfaceToCanvas(view, canvas);
  };
  const dispatch = (msg) => {
    if (stopped) return;
    const [nextModel, nextCmds] = runtime.update(msg, model);
    model = nextModel;
    paint();
    runCmds(nextCmds);
  };
  const runCmds = (cmdList) => {
    for (const cmd of cmdList) {
      void Promise.resolve(cmd(dispatch, pulse.capabilities)).then((out) => {
        if (typeof out === "object" && out !== null && "type" in out) dispatch(out);
      });
    }
  };
  paint();
  runCmds(cmds);
  return {
    paint,
    dispatch,
    stop() {
      stopped = true;
      pulse.dispose();
    }
  };
}
function mountJimBrowser(container, options) {
  const fsBundle = createWebFileSystem(options.files, { storage: options.storage, onSave: options.onSave });
  const rect = container.getBoundingClientRect();
  const canvas = createCanvasElement(container);
  const deps = createWebWorkspaceDependencies({
    fsBundle,
    initialColumns: Math.max(40, Math.floor((rect.width || 640) / CELL_W)),
    initialRows: Math.max(16, Math.floor((rect.height || 440) / CELL_H)),
    initialWorkingDirectory: options.workingDirectory ?? "/workspace",
    onBufferChanged: (path, text) => {
      if (path) options.onChange?.(path, text);
    }
  });
  const driver = createRuntimeDriver(createWorkspaceRuntime(deps), canvas);
  const onKeyDown = (event) => {
    if (event.metaKey) return;
    event.preventDefault();
    driver.dispatch(mapDomKey(event));
  };
  canvas.addEventListener("keydown", onKeyDown);
  return {
    setFile(filePath, content, fileOpts) {
      fsBundle.setFile(filePath, content, fileOpts);
      driver.paint();
    },
    getFile: (filePath) => fsBundle.getFile(filePath)?.content,
    paint: driver.paint,
    stop() {
      driver.stop();
      canvas.removeEventListener("keydown", onKeyDown);
    }
  };
}
export {
  mountJimBrowser
};
