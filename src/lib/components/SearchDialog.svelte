<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { Search, X, FolderSearch } from "$lib/icons";
  import { api } from "$lib/api";
  import type { FileEntry } from "$lib/api/types";
  import { drives } from "$lib/stores/drives.svelte";
  import { fileKind, type FileKind } from "$lib/util/filekind";
  import { formatBytes } from "$lib/util/format";
  import type { Location } from "$lib/util/location";
  import FileIcon from "./FileIcon.svelte";

  let {
    current,
    homePath,
    onClose,
    onOpen,
    onShowInFolder,
  }: {
    /** The folder on screen when Search was opened: the default place to look. */
    current: Location;
    homePath: string | null;
    onClose: () => void;
    /** Opens a found item (a folder is browsed, a file opened). */
    onOpen: (where: Location, entry: FileEntry) => void;
    /** Browses to the folder that holds a found item. */
    onShowInFolder: (where: Location, entry: FileEntry) => void;
  } = $props();

  type Where = { key: string; label: string; loc: Location };
  const places = $derived.by<Where[]>(() => {
    const list: Where[] = [{ key: "here", label: "This folder", loc: current }];
    if (homePath) list.push({ key: "home", label: "My files (Home)", loc: { kind: "local", path: homePath } });
    for (const remote of drives.remotes) {
      list.push({ key: `r:${remote.name}`, label: drives.displayName(remote), loc: { kind: "remote", remote: remote.name, path: "" } });
    }
    return list;
  });

  type TypeId = "all" | "folders" | FileKind;
  const TYPES: { id: TypeId; label: string }[] = [
    { id: "all", label: "Everything" },
    { id: "folders", label: "Folders" },
    { id: "image", label: "Pictures" },
    { id: "document", label: "Documents" },
    { id: "pdf", label: "PDFs" },
    { id: "spreadsheet", label: "Spreadsheets" },
    { id: "audio", label: "Music" },
    { id: "video", label: "Videos" },
    { id: "archive", label: "Archives" },
  ];
  const DATES: { days: number | null; label: string }[] = [
    { days: null, label: "Any time" },
    { days: 1, label: "Today" },
    { days: 7, label: "This week" },
    { days: 31, label: "This month" },
    { days: 365, label: "This year" },
  ];
  const MB = 1024 * 1024;
  const SIZES: { id: string; label: string; min: number | null; max: number | null }[] = [
    { id: "any", label: "Any size", min: null, max: null },
    { id: "small", label: "Small (under 1 MB)", min: null, max: MB },
    { id: "medium", label: "Medium (1–100 MB)", min: MB, max: 100 * MB },
    { id: "large", label: "Large (over 100 MB)", min: 100 * MB, max: null },
  ];

  let query = $state("");
  let whereKey = $state("here");
  let type = $state<TypeId>("all");
  let days = $state<number | null>(null);
  let sizeId = $state("any");
  let includeHidden = $state(false);

  let searchId = 0;
  let running = $state(false);
  let searched = $state(false);
  let results = $state<FileEntry[]>([]);
  let resultLoc = $state<Location | null>(null);
  let resultLabel = $state("");
  let limited = $state(false);
  let failed = $state<string | null>(null);
  let picked = $state<string | null>(null);
  let input: HTMLInputElement | undefined = $state();

  function keep(entry: FileEntry): boolean {
    if (type === "all") return true;
    if (type === "folders") return entry.isDir;
    if (entry.isDir) return false;
    const kind = fileKind(entry.name, false);
    // "Documents" means office files of any sort, as in Windows: PDFs, sheets and slides too.
    if (type === "document") return kind === "document" || kind === "pdf" || kind === "spreadsheet" || kind === "presentation";
    return kind === type;
  }
  const shown = $derived(results.filter(keep));

  function start() {
    const where = places.find((p) => p.key === whereKey) ?? places[0];
    const size = SIZES.find((s) => s.id === sizeId) ?? SIZES[0];
    searchId = Date.now();
    results = [];
    limited = false;
    failed = null;
    picked = null;
    searched = true;
    running = true;
    resultLoc = where.loc;
    resultLabel = where.loc.kind === "remote" ? where.label : "";
    const loc = where.loc;
    void api
      .searchStart({
        id: searchId,
        kind: loc.kind,
        remote: loc.kind === "remote" ? loc.remote : null,
        root: loc.path,
        query: query.trim(),
        modifiedDays: days,
        minSize: size.min,
        maxSize: size.max,
        includeHidden,
        filesOnly: type !== "all" && type !== "folders",
      })
      .catch((err) => {
        running = false;
        failed = String(err?.message ?? err);
      });
  }

  function stop() {
    void api.searchStop();
    running = false;
  }

  function close() {
    if (running) void api.searchStop();
    onClose();
  }

  /** The folder that holds an item, shown under its name so people know where it is. */
  function folderOf(entry: FileEntry): string {
    const i = Math.max(entry.path.lastIndexOf("/"), entry.path.lastIndexOf("\\"));
    const dir = i > 0 ? entry.path.slice(0, i) : "";
    if (resultLoc?.kind === "remote") return `${resultLabel}${dir ? " › " + dir.replaceAll("/", " › ") : ""}`;
    if (homePath && dir.startsWith(homePath)) return `Home${dir.slice(homePath.length).replaceAll("/", " › ")}`;
    return dir || "/";
  }

  function when(text: string | null | undefined): string {
    if (!text) return "";
    const d = new Date(text);
    return Number.isNaN(d.getTime()) ? "" : d.toLocaleDateString(undefined, { day: "numeric", month: "short", year: "numeric" });
  }

  let stopHits: UnlistenFn | undefined;
  let stopDone: UnlistenFn | undefined;
  onMount(() => {
    input?.focus();
    void listen<{ id: number; entries: FileEntry[] }>("search://hits", (e) => {
      if (e.payload.id === searchId) results = results.concat(e.payload.entries);
    }).then((f) => (stopHits = f));
    void listen<{ id: number; limited: boolean; error: string | null }>("search://done", (e) => {
      if (e.payload.id !== searchId) return;
      running = false;
      limited = e.payload.limited;
      failed = e.payload.error;
    }).then((f) => (stopDone = f));
  });
  onDestroy(() => {
    stopHits?.();
    stopDone?.();
    if (running) void api.searchStop();
  });

  function keydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.stopPropagation();
      close();
    }
  }
</script>

<div class="overlay" role="presentation" onclick={(e) => e.target === e.currentTarget && close()}>
  <div class="window" role="dialog" aria-modal="true" aria-label="Search for files" tabindex="-1" onkeydown={keydown}>
    <header>
      <FolderSearch size={20} strokeWidth={1.75} aria-hidden="true" />
      <h2>Search for files</h2>
      <button type="button" class="close" aria-label="Close" onclick={close}><X size={16} strokeWidth={2} /></button>
    </header>

    <form onsubmit={(e) => { e.preventDefault(); start(); }}>
      <label class="field big">
        <span>What are you looking for?</span>
        <span class="query">
          <Search size={16} strokeWidth={1.75} aria-hidden="true" />
          <input bind:this={input} bind:value={query} placeholder="Part of the name, e.g. invoice, holiday, or *.pdf" spellcheck="false" />
        </span>
      </label>

      <div class="row">
        <label class="field">
          <span>Look in</span>
          <select bind:value={whereKey}>
            {#each places as place (place.key)}
              <option value={place.key}>{place.label}</option>
            {/each}
          </select>
        </label>
        <label class="field">
          <span>Changed</span>
          <select bind:value={days}>
            {#each DATES as d (d.label)}
              <option value={d.days}>{d.label}</option>
            {/each}
          </select>
        </label>
        <label class="field">
          <span>Size</span>
          <select bind:value={sizeId}>
            {#each SIZES as s (s.id)}
              <option value={s.id}>{s.label}</option>
            {/each}
          </select>
        </label>
      </div>

      <div class="field">
        <span>Kind of file</span>
        <div class="chips" role="radiogroup" aria-label="Kind of file">
          {#each TYPES as t (t.id)}
            <button type="button" class="chip" class:on={type === t.id} role="radio" aria-checked={type === t.id} onclick={() => (type = t.id)}>{t.label}</button>
          {/each}
        </div>
      </div>

      <div class="go">
        <label class="check"><input type="checkbox" bind:checked={includeHidden} /> Include hidden files</label>
        {#if running}
          <button type="button" class="secondary" onclick={stop}>Stop</button>
        {/if}
        <button type="submit" class="primary">Search</button>
      </div>
    </form>

    <div class="status">
      {#if running}
        <span class="searching"><span class="spinner" aria-hidden="true"></span>Searching… {shown.length} found so far</span>
      {:else if failed}
        <span class="error">Search didn't finish: {failed}</span>
      {:else if searched}
        {shown.length === 0 ? "Nothing found. Try fewer words, or look in a different place." : `${shown.length} found`}{limited ? " (showing the first 5,000; add more words to narrow it down)" : ""}
      {:else}
        Tip: leave the name empty to find, for example, all pictures changed this week.
      {/if}
    </div>

    <div class="progress" class:on={running} aria-hidden="true"><span></span></div>

    <div class="results" role="listbox" aria-label="Search results">
      {#each shown as entry (entry.path)}
        <div
          class="hit"
          class:picked={picked === entry.path}
          role="option"
          aria-selected={picked === entry.path}
          tabindex="0"
          onclick={() => (picked = entry.path)}
          ondblclick={() => resultLoc && onOpen(resultLoc, entry)}
          onkeydown={(e) => { if (e.key === "Enter" && resultLoc) onOpen(resultLoc, entry); }}
        >
          <FileIcon name={entry.name} isDir={entry.isDir} size={28} />
          <span class="names">
            <span class="name">{entry.name}</span>
            <span class="where">{folderOf(entry)}</span>
          </span>
          <span class="meta">{entry.isDir ? "Folder" : formatBytes(entry.size)}</span>
          <span class="meta date">{when(entry.modTime)}</span>
          <button type="button" class="link" title="Open the folder that holds this" onclick={(e) => { e.stopPropagation(); if (resultLoc) onShowInFolder(resultLoc, entry); }}>Open folder</button>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.3);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 60;
    padding: 16px;
  }
  .window {
    width: min(820px, 100%);
    height: min(640px, 100%);
    display: flex;
    flex-direction: column;
    background: var(--window-bg);
    color: var(--text);
    border-radius: 12px;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.35);
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 16px 6px;
  }
  header :global(svg) {
    color: var(--accent);
  }
  h2 {
    flex: 1;
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }
  .close {
    border: none;
    background: none;
    padding: 4px;
    border-radius: 6px;
    color: var(--text-secondary);
  }
  .close:hover {
    background: var(--control-bg);
  }
  form {
    display: grid;
    gap: 12px;
    padding: 8px 16px 12px;
    border-bottom: 1px solid var(--border, rgba(127, 127, 127, 0.25));
  }
  .field {
    display: grid;
    gap: 5px;
    min-width: 0;
  }
  .field > span {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
  }
  .query {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 10px;
    border: 1px solid var(--border, rgba(127, 127, 127, 0.35));
    border-radius: 8px;
    background: var(--control-bg);
  }
  .query:focus-within {
    border-color: var(--accent);
  }
  .query input {
    flex: 1;
    border: none;
    outline: none;
    background: none;
    padding: 9px 0;
    font-size: 15px;
    color: inherit;
  }
  .row {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
  }
  select {
    padding: 6px 8px;
    border-radius: 6px;
    border: 1px solid var(--border, rgba(127, 127, 127, 0.35));
    background: var(--control-bg);
    color: inherit;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    padding: 4px 11px;
    border-radius: 999px;
    border: 1px solid var(--border, rgba(127, 127, 127, 0.35));
    background: none;
    color: inherit;
    font-size: 12.5px;
  }
  .chip.on {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
  }
  .go {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .check {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    color: var(--text-secondary);
  }
  .primary,
  .secondary {
    padding: 7px 18px;
    border-radius: 7px;
    font-weight: 500;
  }
  .primary {
    border: none;
    background: var(--accent);
    color: #fff;
  }
  .secondary {
    border: 1px solid var(--border, rgba(127, 127, 127, 0.35));
    background: none;
    color: inherit;
  }
  .status {
    padding: 8px 16px;
    font-size: 12.5px;
    color: var(--text-secondary);
  }
  .searching {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--text);
  }
  .spinner {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    border: 2px solid color-mix(in srgb, var(--accent) 25%, transparent);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  .progress {
    height: 3px;
    margin: 0 16px 6px;
    border-radius: 2px;
    overflow: hidden;
    background: transparent;
  }
  .progress.on {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }
  .progress span {
    display: none;
    width: 35%;
    height: 100%;
    border-radius: 2px;
    background: var(--accent);
  }
  .progress.on span {
    display: block;
    animation: slide 1.2s ease-in-out infinite;
  }
  @keyframes slide {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(290%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .spinner,
    .progress.on span {
      animation-duration: 3s;
    }
  }
  .error {
    color: #d9443a;
  }
  .results {
    flex: 1;
    overflow: auto;
    padding: 0 8px 8px;
  }
  .hit {
    display: grid;
    grid-template-columns: 28px minmax(0, 1fr) 80px 100px auto;
    align-items: center;
    gap: 10px;
    padding: 6px 8px;
    border-radius: 7px;
    cursor: default;
  }
  .hit:hover {
    background: var(--control-bg);
  }
  .hit.picked {
    background: var(--sidebar-selected, var(--control-bg));
  }
  .names {
    display: grid;
    min-width: 0;
  }
  .name,
  .where {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .where,
  .meta {
    font-size: 11.5px;
    color: var(--text-secondary);
  }
  .meta {
    text-align: right;
  }
  .link {
    border: none;
    background: none;
    color: var(--accent);
    font-size: 12px;
    padding: 2px 4px;
    visibility: hidden;
  }
  .hit:hover .link,
  .hit.picked .link {
    visibility: visible;
  }
  @media (max-width: 600px) {
    .row {
      grid-template-columns: 1fr;
    }
    .hit {
      grid-template-columns: 28px minmax(0, 1fr) auto;
    }
    .date,
    .meta {
      display: none;
    }
  }
</style>
