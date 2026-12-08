/* Shared interactive state & realistic dataset for Quire visual prototypes */
(function () {
  const ITEMS = [
    {
      key: "VASW2017",
      title: "Attention Is All You Need",
      authors: "Vaswani, Shazeer, Parmar et al.",
      bibtexAuthor: "Vaswani, Ashish and Shazeer, Noam and Parmar, Niki",
      year: 2017,
      venue: "NeurIPS",
      citekey: "vaswani2017attention",
      doi: "10.5555/3295222.3295349",
      url: "https://arxiv.org/abs/1706.03762",
      abstract: "We propose a new simple network architecture, the Transformer, based solely on attention mechanisms, dispensing with recurrence and convolutions entirely.",
      collections: ["ml-foundations"],
      tags: ["transformers", "architecture"],
      syncPolicy: "cloud",
      aiPolicy: "cloud",
      notes: "Foundational self-attention formulation; compare multi-head scaling cost with flash attention.",
      pdfName: "Vaswani_2017_attention.pdf",
      annotations: [
        { id: "a1", page: "1", color: "yellow", text: "We propose a new simple network architecture, the Transformer, based solely on attention mechanisms.", comment: "Core architectural claim." },
        { id: "a2", page: "4", color: "blue", text: "Multi-head attention allows the model to jointly attend to information from different representation subspaces.", comment: "Check head dimension d_k = d_model / h." }
      ]
    },
    {
      key: "KAPL2020",
      title: "Scaling Laws for Neural Language Models",
      authors: "Kaplan, McCandlish, Henighan et al.",
      bibtexAuthor: "Kaplan, Jared and McCandlish, Sam and Henighan, Tom",
      year: 2020,
      venue: "arXiv",
      citekey: "kaplan2020scaling",
      doi: "10.48550/arXiv.2001.08361",
      url: "https://arxiv.org/abs/2001.08361",
      abstract: "We study empirical scaling laws for language model performance on the cross-entropy loss across seven orders of magnitude in compute, dataset size, and parameters.",
      collections: ["ml-foundations"],
      tags: ["scaling", "transformers"],
      syncPolicy: "cloud",
      aiPolicy: "cloud",
      notes: "Power-law exponents over compute budget C, dataset size D, and parameter count N.",
      pdfName: "Kaplan_2020_scaling.pdf",
      annotations: [
        { id: "a3", page: "2", color: "green", text: "Performance depends strongly on scale, weakly on model shape.", comment: "Compare against Chinchilla optimal token ratios." }
      ]
    },
    {
      key: "JUMP2021",
      title: "Highly accurate protein structure prediction with AlphaFold",
      authors: "Jumper, Evans, Pritzel et al.",
      bibtexAuthor: "Jumper, John and Evans, Richard and Pritzel, Alexander",
      year: 2021,
      venue: "Nature",
      citekey: "jumper2021alphafold",
      doi: "10.1038/s41586-021-03819-2",
      url: "https://www.nature.com/articles/s41586-021-03819-2",
      abstract: "Here we provide the first computational method that can regularly predict protein structures with atomic accuracy even in cases in which no similar structure is known.",
      collections: ["bio-ai"],
      tags: ["structural-biology", "evoformer"],
      syncPolicy: "cloud",
      aiPolicy: "cloud",
      notes: "Evoformer + IPA structure module; recycling improves side-chain accuracy.",
      pdfName: "Jumper_2021_alphafold.pdf",
      annotations: [
        { id: "a4", page: "3", color: "yellow", text: "Iterative refinement via recycling passes the previous structure predictions back into the network.", comment: "Key accuracy boost without extra weights." }
      ]
    },
    {
      key: "SHAN1948",
      title: "A Mathematical Theory of Communication",
      authors: "Shannon, C. E.",
      bibtexAuthor: "Shannon, Claude E.",
      year: 1948,
      venue: "Bell Syst. Tech. J.",
      citekey: "shannon1948mathematical",
      doi: "10.1002/j.1538-7305.1948.tb01338.x",
      url: "https://ieeexplore.ieee.org/document/6773024",
      abstract: "The fundamental problem of communication is that of reproducing at one point either exactly or approximately a message selected at another point.",
      collections: ["classics"],
      tags: ["information-theory"],
      syncPolicy: "cloud",
      aiPolicy: "cloud",
      notes: "Source coding theorem and noisy-channel capacity bounds.",
      pdfName: "Shannon_1948_communication.pdf",
      annotations: []
    },
    {
      key: "BUSH1945",
      title: "As We May Think",
      authors: "Bush, Vannevar",
      bibtexAuthor: "Bush, Vannevar",
      year: 1945,
      venue: "The Atlantic",
      citekey: "bush1945think",
      doi: "",
      url: "https://www.theatlantic.com/magazine/archive/1945/07/as-we-may-think/303881/",
      abstract: "Consider a future device for individual use, which is a sort of mechanized private file and library: the Memex.",
      collections: ["classics", "hci-tools"],
      tags: ["memex", "hypertext"],
      syncPolicy: "cloud",
      aiPolicy: "cloud",
      notes: "Associative trails anticipate modern bidirectional linking in Obsidian.",
      pdfName: "Bush_1945_think.pdf",
      annotations: [
        { id: "a5", page: "6", color: "blue", text: "Wholly new forms of encyclopedias will appear, ready-made with a mesh of associative trails.", comment: "Direct inspiration for Quire link graphs." }
      ]
    },
    {
      key: "WEI2022C",
      title: "Chain-of-Thought Prompting Elicits Reasoning in Large Language Models",
      authors: "Wei, Wang, Schuurmans et al.",
      bibtexAuthor: "Wei, Jason and Wang, Xuezhi and Schuurmans, Dale",
      year: 2022,
      venue: "NeurIPS",
      citekey: "wei2022chain",
      doi: "10.48550/arXiv.2201.11903",
      url: "https://arxiv.org/abs/2201.11903",
      abstract: "We explore how generating a chain of thought—a series of intermediate reasoning steps—significantly improves the ability of large language models to perform complex reasoning.",
      collections: ["ml-foundations"],
      tags: ["reasoning", "prompting"],
      syncPolicy: "cloud",
      aiPolicy: "cloud",
      notes: "Emerges cleanly above ~100B parameters on arithmetic and commonsense benchmarks.",
      pdfName: "Wei_2022_chain.pdf",
      annotations: []
    },
    {
      key: "PRIV2026",
      title: "Local-First Citation Graphs for Clinical Trial Reviews",
      authors: "Nyamads, A.",
      bibtexAuthor: "Nyamads, A.",
      year: 2026,
      venue: "Working Manuscript",
      citekey: "nyamads2026local",
      doi: "",
      url: "https://internal.lab.local/drafts/citation-graphs",
      abstract: "Unpublished grant manuscript detailing air-gapped citation provenance and local vector indexing.",
      collections: ["confidential-grants"],
      tags: ["_private", "local-first"],
      syncPolicy: "local_only",
      aiPolicy: "local_ollama",
      notes: "Internal reviewer comments: keep strictly on-device until IRB sign-off.",
      pdfName: "Nyamads_2026_local.pdf",
      annotations: [
        { id: "a6", page: "1", color: "yellow", text: "All patient-adjacent protocol PDFs must resolve embeddings locally without external egress.", comment: "Enforced via Quire PolicyScope." }
      ]
    },
    {
      key: "LABP2026",
      title: "Internal Lab Protocol: Assay Quality Control & Reagent Lot Tracking",
      authors: "BioCore Operations",
      bibtexAuthor: "BioCore Operations",
      year: 2026,
      venue: "Internal SOP",
      citekey: "biocore2026assay",
      doi: "",
      url: "",
      abstract: "Standard operating procedure for wet-lab sample tracking and blinded lot codes.",
      collections: ["confidential-grants"],
      tags: ["_private", "sop"],
      syncPolicy: "local_only",
      aiPolicy: "disabled",
      notes: "Do not upload to cloud sync or send to any AI endpoint.",
      pdfName: "BioCore_2026_assay.pdf",
      annotations: []
    }
  ];

  const COLLECTIONS = [
    { key: "all", name: "All Items", lock: false },
    { key: "ml-foundations", name: "ML Foundations", lock: false },
    { key: "bio-ai", name: "Bio & Folding", lock: false },
    { key: "classics", name: "Classics & HCI", lock: false },
    { key: "confidential-grants", name: "Confidential Grants", lock: true }
  ];

  function createQuireApp(variant) {
    const state = {
      items: JSON.parse(JSON.stringify(ITEMS)),
      activeCollection: "all",
      activeTag: null,
      search: "",
      selectedKey: "VASW2017",
      view: "library",
      aiOpen: false,
      paletteOpen: false,
      focusedAnnId: "a1",
      exportFormat: "bibtex",
      rules: {
        includeAbstract: false,
        includeUrls: false,
        includeFilePaths: false,
        includeNotes: false,
        skipPrivate: true
      },
      aiMessages: []
    };

    const root = document.getElementById("quire-root");
    const themeParam = new URLSearchParams(window.location.search).get("theme");
    if (themeParam === "dark") {
      document.documentElement.setAttribute("data-theme", "dark");
    }

    function filteredItems() {
      const q = state.search.trim().toLowerCase();
      return state.items.filter((it) => {
        if (state.activeCollection !== "all" && !it.collections.includes(state.activeCollection)) return false;
        if (state.activeTag && !it.tags.includes(state.activeTag)) return false;
        if (!q) return true;
        return (
          it.title.toLowerCase().includes(q) ||
          it.authors.toLowerCase().includes(q) ||
          it.citekey.toLowerCase().includes(q) ||
          it.venue.toLowerCase().includes(q) ||
          it.tags.some((t) => t.toLowerCase().includes(q))
        );
      });
    }

    function selectedItem() {
      return state.items.find((i) => i.key === state.selectedKey) || filteredItems()[0] || state.items[0];
    }

    function computeExportProof(item) {
      const r = state.rules;
      const itemsToExport = filteredItems();
      let excludedPrivate = 0;
      let strippedCount = 0;

      const targetItems = [item];
      itemsToExport.forEach((it) => {
        if (r.skipPrivate && it.tags.includes("_private")) excludedPrivate++;
      });

      if (r.skipPrivate && item.tags.includes("_private")) {
        return {
          text: `% Excluded by rule: item carries '_private' tag\n% Uncheck "Skip _private" to include in preview.`,
          strippedCount: 0,
          excludedPrivate
        };
      }

      if (!r.includeAbstract && item.abstract) strippedCount++;
      if (!r.includeUrls && item.url) strippedCount++;
      if (!r.includeFilePaths && item.pdfName) strippedCount++;
      if (!r.includeNotes && item.notes) strippedCount++;

      let text = "";
      if (state.exportFormat === "bibtex") {
        const lines = [
          `  title = {{${item.title}}}`,
          `  author = {${item.bibtexAuthor}}`,
          `  year = {${item.year}}`,
          `  journal = {${item.venue}}`
        ];
        if (item.doi) lines.push(`  doi = {${item.doi}}`);
        if (r.includeUrls && item.url) lines.push(`  url = {${item.url}}`);
        if (r.includeAbstract && item.abstract) lines.push(`  abstract = {${item.abstract}}`);
        if (r.includeFilePaths && item.pdfName) lines.push(`  file = {storage/${item.key}/${item.pdfName}}`);
        if (r.includeNotes && item.notes) lines.push(`  annotation = {${item.notes}}`);
        text = `@article{${item.citekey},\n${lines.join(",\n")}\n}`;
      } else if (state.exportFormat === "markdown") {
        const fm = [
          `---`,
          `citekey: ${item.citekey}`,
          `title: "${item.title}"`,
          `year: ${item.year}`,
          `venue: "${item.venue}"`
        ];
        if (r.includeUrls && item.url) fm.push(`url: "${item.url}"`);
        fm.push(`---`, ``, `# ${item.title}`);
        if (r.includeAbstract && item.abstract) fm.push(``, `## Abstract`, item.abstract);
        if (r.includeNotes && item.notes) fm.push(``, `## Notes`, item.notes);
        if (r.includeFilePaths && item.pdfName) fm.push(``, `PDF: [[${item.pdfName}]]`);
        text = fm.join("\n");
      } else {
        const obj = {
          id: item.citekey,
          type: "article-journal",
          title: item.title,
          "container-title": item.venue,
          issued: { "date-parts": [[item.year]] }
        };
        if (item.doi) obj.DOI = item.doi;
        if (r.includeUrls && item.url) obj.URL = item.url;
        if (r.includeAbstract && item.abstract) obj.abstract = item.abstract;
        text = JSON.stringify([obj], null, 2);
      }

      return { text, strippedCount, excludedPrivate, totalShown: itemsToExport.length };
    }

    function showToast(msg) {
      const el = document.getElementById("quire-toast");
      if (!el) return;
      el.textContent = msg;
      el.classList.add("is-visible");
      clearTimeout(el._timer);
      el._timer = setTimeout(() => el.classList.remove("is-visible"), 1900);
    }

    function iconSvg(name) {
      const icons = {
        search: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>',
        folder: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z"/></svg>',
        lock: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>',
        spark: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v4"/><path d="M12 17v4"/><path d="M3 12h4"/><path d="M17 12h4"/><path d="m5.6 5.6 2.8 2.8"/><path d="m15.6 15.6 2.8 2.8"/><path d="m18.4 5.6-2.8 2.8"/><path d="m8.4 15.6-2.8 2.8"/></svg>',
        sun: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>',
        copy: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>',
        arrowLeft: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m12 19-7-7 7-7"/><path d="M19 12H5"/></svg>',
        book: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20"/></svg>'
      };
      return icons[name] || "";
    }

    function escapeHtml(s) {
      return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
    }

    function render() {
      const visible = filteredItems();
      const item = selectedItem();
      const proof = computeExportProof(item);
      const allTags = Array.from(new Set(state.items.flatMap((i) => i.tags))).sort();

      const guideSpan = visible.length
        ? `${visible[0].authors.split(",")[0]} ${visible[0].year} — ${visible[visible.length - 1].authors.split(",")[0]} ${visible[visible.length - 1].year}`
        : "Empty filter";

      const isDark = document.documentElement.getAttribute("data-theme") === "dark";

      const centerHtml =
        state.view === "library"
          ? `
        <div class="pane-header">
          <h1 class="pane-title">${
            state.activeTag
              ? `Tag: ${escapeHtml(state.activeTag)}`
              : escapeHtml(COLLECTIONS.find((c) => c.key === state.activeCollection)?.name || "Library")
          }</h1>
          <span class="pane-meta">${visible.length} items</span>
        </div>
        <div class="table-wrap">
          <table class="item-table">
            <thead>
              <tr>
                <th class="col-title">Title</th>
                <th class="col-authors">Authors</th>
                <th class="col-year">Year</th>
                <th class="col-venue">Venue</th>
                <th class="col-citekey">Citekey</th>
              </tr>
            </thead>
            <tbody>
              ${
                visible.length === 0
                  ? `<tr><td colspan="5" style="padding:28px 16px;color:var(--muted);">No papers match "${escapeHtml(state.search)}". Clear the filter or press ⌘K to switch collections.</td></tr>`
                  : visible
                      .map((row) => {
                        const pipClass = row.aiPolicy === "disabled" ? "disabled" : row.syncPolicy === "local_only" ? "local_only" : "cloud";
                        const isSel = row.key === item.key;
                        return `
                        <tr data-item-key="${row.key}" class="${isSel ? "is-selected" : ""}">
                          <td class="col-title"><div class="title-cell"><span class="policy-pip ${pipClass}" title="Sync: ${row.syncPolicy}, AI: ${row.aiPolicy}"></span><span class="title-text">${escapeHtml(row.title)}</span></div></td>
                          <td class="col-authors">${escapeHtml(row.authors)}</td>
                          <td class="col-year">${row.year}</td>
                          <td class="col-venue">${escapeHtml(row.venue)}</td>
                          <td class="col-citekey">${escapeHtml(row.citekey)}</td>
                        </tr>`;
                      })
                      .join("")
              }
            </tbody>
          </table>
        </div>`
          : `
        <div class="pane-header">
          <h1 class="pane-title">${escapeHtml(item.pdfName)}</h1>
          <span class="pane-meta">${item.annotations.length} annotations · Non-destructive SQLite layer</span>
        </div>
        <div class="reader-view">
          <div class="reader-canvas">
            <article class="paper-sheet">
              <h2>${escapeHtml(item.title)}</h2>
              <div class="paper-byline">${escapeHtml(item.authors)} · ${escapeHtml(item.venue)} (${item.year}) · <span style="font-family:var(--font-mono)">${escapeHtml(item.citekey)}</span></div>
              <div class="paper-section-title">Abstract</div>
              <p class="paper-paragraph">${escapeHtml(item.abstract)}</p>
              <div class="paper-section-title">Excerpted Passages &amp; Margin Anchors</div>
              <p class="paper-paragraph">
                ${
                  item.annotations.length
                    ? item.annotations
                        .map(
                          (ann) =>
                            `<span class="hl ${ann.color} ${state.focusedAnnId === ann.id ? "is-focused" : ""}" data-ann-id="${ann.id}">${escapeHtml(ann.text)}</span> `
                        )
                        .join("")
                    : "No highlights recorded on this document yet. Select text in the reader to anchor a margin annotation without altering the underlying PDF binary."
                }
              </p>
              <p class="paper-paragraph" style="color:var(--muted);">
                Stored in Quire managed storage under <span style="font-family:var(--font-mono)">storage/${item.key}/${escapeHtml(item.pdfName)}</span>. Annotations sync incrementally via versioned deltas while PDF bytes deduplicate by SHA-256 in Cloudflare R2.
              </p>
            </article>
          </div>
          <aside class="reader-notes-rail">
            <div class="section-heading">Annotations (${item.annotations.length})</div>
            ${
              item.annotations.length
                ? item.annotations
                    .map(
                      (ann) => `
                  <div class="ann-item ${state.focusedAnnId === ann.id ? "is-focused" : ""}" data-ann-id="${ann.id}">
                    <div class="ann-meta"><span class="ann-swatch" style="background:var(--hl-${ann.color})"></span><span>Page ${escapeHtml(ann.page)}</span></div>
                    <div class="ann-quote">"${escapeHtml(ann.text)}"</div>
                    <div class="ann-comment">${escapeHtml(ann.comment)}</div>
                  </div>`
                    )
                    .join("")
                : `<div style="font-size:12.5px;color:var(--muted);">No highlights yet for this paper.</div>`
            }
          </aside>
        </div>`;

      const policyControlsHtml = `
        <div class="policy-row">
          <span class="policy-label">Sync boundary</span>
          <div class="segmented" role="group" aria-label="Sync policy">
            <button class="segmented-btn ${item.syncPolicy === "cloud" ? "is-active" : ""}" data-set-sync="cloud">Cloud (R2)</button>
            <button class="segmented-btn ${item.syncPolicy === "local_only" ? "is-active" : ""}" data-set-sync="local_only">Local Only</button>
          </div>
        </div>
        <div class="policy-row">
          <span class="policy-label">AI access</span>
          <div class="segmented" role="group" aria-label="AI policy">
            <button class="segmented-btn ${item.aiPolicy === "cloud" ? "is-active" : ""}" data-set-ai="cloud">Cloud</button>
            <button class="segmented-btn ${item.aiPolicy === "local_ollama" ? "is-active" : ""}" data-set-ai="local_ollama">Ollama</button>
            <button class="segmented-btn ${item.aiPolicy === "disabled" ? "is-active" : ""}" data-set-ai="disabled">Off</button>
          </div>
        </div>`;

      const proofControlsHtml = `
        <div class="proof-controls">
          <label class="check-toggle"><input type="checkbox" data-rule="includeAbstract" ${state.rules.includeAbstract ? "checked" : ""}/> Abstract</label>
          <label class="check-toggle"><input type="checkbox" data-rule="includeUrls" ${state.rules.includeUrls ? "checked" : ""}/> URLs</label>
          <label class="check-toggle"><input type="checkbox" data-rule="includeFilePaths" ${state.rules.includeFilePaths ? "checked" : ""}/> File path</label>
          <label class="check-toggle"><input type="checkbox" data-rule="includeNotes" ${state.rules.includeNotes ? "checked" : ""}/> Notes</label>
          <label class="check-toggle"><input type="checkbox" data-rule="skipPrivate" ${state.rules.skipPrivate ? "checked" : ""}/> Skip _private</label>
        </div>
        <div class="ledger-bar">
          <span><strong>${proof.strippedCount}</strong> fields stripped · <strong>${proof.excludedPrivate}</strong> _private items skipped</span>
          <button class="btn" id="copy-proof-btn">${iconSvg("copy")} Copy</button>
        </div>
        <pre class="proof-pre">${escapeHtml(proof.text)}</pre>`;

      const formatTabsHtml = `
        <div class="segmented" role="group" aria-label="Export format">
          <button class="segmented-btn ${state.exportFormat === "bibtex" ? "is-active" : ""}" data-format="bibtex">BibTeX</button>
          <button class="segmented-btn ${state.exportFormat === "markdown" ? "is-active" : ""}" data-format="markdown">Obsidian</button>
          <button class="segmented-btn ${state.exportFormat === "csl" ? "is-active" : ""}" data-format="csl">CSL</button>
        </div>`;

      let inspectorHtml = "";
      if (variant === "proof-sheet") {
        inspectorHtml = `
          <div class="inspector-section">
            <h2 class="inspector-title">${escapeHtml(item.title)}</h2>
            <div class="inspector-sub">${escapeHtml(item.authors)} · ${item.year}</div>
            <div class="meta-grid">
              <span class="meta-key">Citekey</span><span class="meta-val mono">${escapeHtml(item.citekey)}</span>
              <span class="meta-key">Venue</span><span class="meta-val">${escapeHtml(item.venue)}</span>
              <span class="meta-key">DOI</span><span class="meta-val mono">${escapeHtml(item.doi || "—")}</span>
              <span class="meta-key">File</span><span class="meta-val mono">${escapeHtml(item.pdfName)}</span>
            </div>
            <div class="tag-row">${item.tags.map((t) => `<span class="tag-token ${t === "_private" ? "is-private" : ""}">${escapeHtml(t)}</span>`).join("")}</div>
          </div>
          <div class="inspector-section">
            <div class="section-heading"><span>Policy Scope</span></div>
            ${policyControlsHtml}
          </div>
          <div class="inspector-section">
            <div class="section-heading"><span>Live Proof Margin</span>${formatTabsHtml}</div>
            ${proofControlsHtml}
          </div>`;
      } else if (variant === "archival-monograph") {
        inspectorHtml = `
          <div class="inline-strip">
            <div class="segmented" role="group" aria-label="Quick actions">
              <button class="segmented-btn is-active" id="quick-copy-bib">Copy BibTeX</button>
              <button class="segmented-btn" id="quick-copy-md">Obsidian Note</button>
            </div>
            <span class="pane-meta" style="font-family:var(--font-mono)">${escapeHtml(item.citekey)}</span>
          </div>
          <div class="inspector-section">
            <h2 class="inspector-title">${escapeHtml(item.title)}</h2>
            <div class="inspector-sub">${escapeHtml(item.authors)} · ${item.year}</div>
            <div class="meta-grid">
              <span class="meta-key">Venue</span><span class="meta-val">${escapeHtml(item.venue)}</span>
              <span class="meta-key">DOI</span><span class="meta-val mono">${escapeHtml(item.doi || "—")}</span>
              <span class="meta-key">Notes</span><span class="meta-val">${escapeHtml(item.notes)}</span>
            </div>
            <div class="tag-row">${item.tags.map((t) => `<span class="tag-token ${t === "_private" ? "is-private" : ""}">${escapeHtml(t)}</span>`).join("")}</div>
          </div>
          <div class="inspector-section">
            <div class="section-heading"><span>Sync &amp; AI Boundaries</span></div>
            ${policyControlsHtml}
          </div>
          <div class="inspector-section">
            <div class="section-heading"><span>Export Profile</span>${formatTabsHtml}</div>
            ${proofControlsHtml}
          </div>`;
      } else if (variant === "lexicon-plate") {
        const plateColorClass = item.aiPolicy === "disabled" ? "plate-vermilion" : item.syncPolicy === "local_only" ? "plate-vermilion" : "plate-emerald";
        inspectorHtml = `
          <div class="inspector-section">
            <h2 class="inspector-title" style="font-family:var(--font-display);font-size:17px;">${escapeHtml(item.title)}</h2>
            <div class="inspector-sub">${escapeHtml(item.authors)} · ${item.year} · ${escapeHtml(item.venue)}</div>
            <div class="meta-grid">
              <span class="meta-key">Citekey</span><span class="meta-val mono">${escapeHtml(item.citekey)}</span>
              <span class="meta-key">DOI</span><span class="meta-val mono">${escapeHtml(item.doi || "—")}</span>
            </div>
            <div class="tag-row">${item.tags.map((t) => `<span class="tag-token ${t === "_private" ? "is-private" : ""}">${escapeHtml(t)}</span>`).join("")}</div>
          </div>
          <div class="inspector-section">
            <div class="specimen-plate ${plateColorClass}">
              <div class="specimen-plate-head"><span>Plate I · Policy Boundary</span><span style="font-family:var(--font-mono)">${escapeHtml(item.syncPolicy)}</span></div>
              ${policyControlsHtml}
            </div>
            <div class="specimen-plate plate-ultramarine" style="margin-bottom:0;">
              <div class="specimen-plate-head"><span>Plate II · Export Proof</span>${formatTabsHtml}</div>
              ${proofControlsHtml}
            </div>
          </div>`;
      } else {
        inspectorHtml = `
          <div class="inspector-section">
            <h2 class="inspector-title">${escapeHtml(item.title)}</h2>
            <div class="inspector-sub">${escapeHtml(item.authors)} · ${item.year} · ${escapeHtml(item.venue)}</div>
            <div class="canon-split">
              <div class="meta-grid">
                <span class="meta-key">Citekey</span><span class="meta-val mono">${escapeHtml(item.citekey)}</span>
                <span class="meta-key">DOI</span><span class="meta-val mono">${escapeHtml(item.doi || "—")}</span>
                <span class="meta-key">File</span><span class="meta-val mono">${escapeHtml(item.pdfName)}</span>
              </div>
              <div class="tag-row">${item.tags.map((t) => `<span class="tag-token ${t === "_private" ? "is-private" : ""}">${escapeHtml(t)}</span>`).join("")}</div>
            </div>
          </div>
          <div class="inspector-section">
            <div class="section-heading"><span>Boundaries</span></div>
            ${policyControlsHtml}
          </div>
          <div class="inspector-section">
            <div class="section-heading"><span>Paired Export Proof</span>${formatTabsHtml}</div>
            ${proofControlsHtml}
          </div>`;
      }

      const aiNotice =
        item.aiPolicy === "disabled"
          ? `<div class="ai-notice is-blocked"><strong>AI Disabled</strong> — This paper's PolicyScope blocks all local and cloud models from reading its text or notes.</div>`
          : item.aiPolicy === "local_ollama"
          ? `<div class="ai-notice is-local"><strong>Local Ollama Only</strong> — Cloud providers (Gemini, OpenAI, Groq) are blocked. Routed strictly to <span style="font-family:var(--font-mono)">ollama/llama3.3</span>.</div>`
          : `<div class="ai-notice">Active model: <strong>Gemini 3.8 Flash</strong> (live non-legacy catalog). Grounded in <span style="font-family:var(--font-mono)">${escapeHtml(item.citekey)}</span>.</div>`;

      root.innerHTML = `
        <div class="app-shell">
          <header class="topbar">
            <div class="topbar-left">
              <a class="brand-back" href="./index.html" title="Compare all 4 directions">${iconSvg("arrowLeft")} Compare</a>
              <span class="brand-mark">${iconSvg("book")} Quire</span>
              ${variant === "lexicon-plate" ? `<span class="guide-words" title="Live viewport guide words">${escapeHtml(guideSpan)}</span>` : ""}
            </div>
            <div class="topbar-center">
              <div class="search-box">
                <span class="search-icon">${iconSvg("search")}</span>
                <input id="quire-search" class="search-input" type="search" placeholder="Search titles, authors, citekeys, tags…" value="${escapeHtml(state.search)}" />
                <button class="kbd-trigger" id="open-palette-btn" title="Command Palette">⌘K</button>
              </div>
            </div>
            <div class="topbar-right">
              <div class="segmented" role="group" aria-label="Workspace mode">
                <button class="segmented-btn ${state.view === "library" ? "is-active" : ""}" data-view="library">Library</button>
                <button class="segmented-btn ${state.view === "reader" ? "is-active" : ""}" data-view="reader">PDF Reader</button>
              </div>
              <button class="btn btn-ghost ${state.aiOpen ? "is-active" : ""}" id="toggle-ai-btn" title="Quiet AI assistant">${iconSvg("spark")} AI</button>
              <button class="btn icon-btn" id="toggle-theme-btn" title="Toggle Light/Dark theme">${iconSvg("sun")}</button>
            </div>
          </header>

          <main class="workspace ${state.aiOpen ? "has-ai" : ""} ${variant === "monochrome-canon" ? "layout-canon" : ""}">
            <aside class="rail">
              <div>
                <div class="rail-group">
                  <div class="rail-label">Collections</div>
                  ${COLLECTIONS.map((col) => {
                    const count = col.key === "all" ? state.items.length : state.items.filter((i) => i.collections.includes(col.key)).length;
                    const active = state.activeCollection === col.key && !state.activeTag;
                    return `
                      <button class="rail-item ${active ? "is-active" : ""}" data-collection="${col.key}">
                        <span class="rail-item-left">${col.lock ? iconSvg("lock") : iconSvg("folder")}<span class="rail-item-name">${escapeHtml(col.name)}</span></span>
                        <span class="rail-count">${count}</span>
                      </button>`;
                  }).join("")}
                </div>
                <div class="rail-group">
                  <div class="rail-label">Tags</div>
                  ${allTags
                    .map((t) => {
                      const count = state.items.filter((i) => i.tags.includes(t)).length;
                      return `
                        <button class="rail-item ${state.activeTag === t ? "is-active" : ""}" data-tag="${escapeHtml(t)}">
                          <span class="rail-item-left"><span class="rail-item-name">${escapeHtml(t)}</span></span>
                          <span class="rail-count">${count}</span>
                        </button>`;
                    })
                    .join("")}
                </div>
              </div>
              <div class="rail-footer">
                <div class="status-line"><span class="status-dot"></span><span>Cloudflare R2 synced · v42</span></div>
                <div style="font-family:var(--font-mono);font-size:11px;color:var(--faint);">Local :23120 · Zotero untouched</div>
              </div>
            </aside>

            <section class="center-pane">${centerHtml}</section>
            <aside class="inspector">${inspectorHtml}</aside>

            <aside class="ai-panel">
              <div class="pane-header">
                <h2 class="pane-title">Research Assistant</h2>
                <span class="pane-meta">${item.aiPolicy === "local_ollama" ? "Ollama" : item.aiPolicy === "disabled" ? "Blocked" : "Gemini 3.8"}</span>
              </div>
              <div class="ai-body">
                ${aiNotice}
                ${state.aiMessages
                  .map(
                    (m) => `<div class="ai-answer"><strong>${escapeHtml(m.role)}:</strong> ${escapeHtml(m.text)}</div>`
                  )
                  .join("")}
              </div>
              <form class="ai-footer" id="ai-form">
                <input class="ai-input" id="ai-input" type="text" placeholder="${item.aiPolicy === "disabled" ? "Blocked by item policy" : "Ask about this paper…"}" ${item.aiPolicy === "disabled" ? "disabled" : ""} />
                <button class="btn btn-primary" type="submit" ${item.aiPolicy === "disabled" ? "disabled" : ""}>Ask</button>
              </form>
            </aside>
          </main>
        </div>

        <div class="palette-backdrop ${state.paletteOpen ? "is-open" : ""}" id="palette-backdrop">
          <div class="palette-dialog" role="dialog" aria-label="Command palette">
            <input class="palette-input" id="palette-input" type="text" placeholder="Type a command or jump to paper…" />
            <div class="palette-list">
              <button class="palette-item" data-cmd="copy-bib"><span>Copy BibTeX for ${escapeHtml(item.citekey)}</span><span class="palette-hint">Export Profile</span></button>
              <button class="palette-item" data-cmd="toggle-reader"><span>Switch to ${state.view === "library" ? "PDF Reader" : "Library Table"}</span><span class="palette-hint">View</span></button>
              <button class="palette-item" data-cmd="toggle-ai"><span>${state.aiOpen ? "Hide" : "Open"} quiet AI assistant</span><span class="palette-hint">AI</span></button>
              <button class="palette-item" data-cmd="toggle-theme"><span>Switch to ${isDark ? "Light" : "Dark"} mode</span><span class="palette-hint">Theme</span></button>
              ${state.items
                .slice(0, 4)
                .map(
                  (it) => `<button class="palette-item" data-jump-item="${it.key}"><span>Jump to: ${escapeHtml(it.title)}</span><span class="palette-hint">${escapeHtml(it.citekey)}</span></button>`
                )
                .join("")}
            </div>
          </div>
        </div>
        <div class="toast-pill" id="quire-toast" role="status" aria-live="polite"></div>
      `;

      bindEvents(item, proof);
    }

    function bindEvents(item, proof) {
      const searchEl = document.getElementById("quire-search");
      if (searchEl) {
        searchEl.addEventListener("input", (e) => {
          const pos = e.target.selectionStart;
          state.search = e.target.value;
          render();
          const next = document.getElementById("quire-search");
          if (next) {
            next.focus();
            next.setSelectionRange(pos, pos);
          }
        });
      }

      document.querySelectorAll("[data-collection]").forEach((btn) => {
        btn.addEventListener("click", () => {
          state.activeCollection = btn.getAttribute("data-collection");
          state.activeTag = null;
          render();
        });
      });

      document.querySelectorAll("[data-tag]").forEach((btn) => {
        btn.addEventListener("click", () => {
          const t = btn.getAttribute("data-tag");
          state.activeTag = state.activeTag === t ? null : t;
          state.activeCollection = "all";
          render();
        });
      });

      document.querySelectorAll("[data-item-key]").forEach((tr) => {
        tr.addEventListener("click", () => {
          state.selectedKey = tr.getAttribute("data-item-key");
          const sel = selectedItem();
          state.focusedAnnId = sel.annotations[0]?.id || null;
          render();
        });
      });

      document.querySelectorAll("[data-view]").forEach((btn) => {
        btn.addEventListener("click", () => {
          state.view = btn.getAttribute("data-view");
          render();
        });
      });

      document.querySelectorAll("[data-ann-id]").forEach((el) => {
        el.addEventListener("click", () => {
          state.focusedAnnId = el.getAttribute("data-ann-id");
          render();
        });
      });

      document.querySelectorAll("[data-format]").forEach((btn) => {
        btn.addEventListener("click", () => {
          state.exportFormat = btn.getAttribute("data-format");
          render();
        });
      });

      document.querySelectorAll("[data-rule]").forEach((chk) => {
        chk.addEventListener("change", () => {
          const key = chk.getAttribute("data-rule");
          state.rules[key] = chk.checked;
          render();
        });
      });

      document.querySelectorAll("[data-set-sync]").forEach((btn) => {
        btn.addEventListener("click", () => {
          item.syncPolicy = btn.getAttribute("data-set-sync");
          showToast(`Sync policy set to ${item.syncPolicy === "local_only" ? "Local Only" : "Cloud (R2)"}`);
          render();
        });
      });

      document.querySelectorAll("[data-set-ai]").forEach((btn) => {
        btn.addEventListener("click", () => {
          item.aiPolicy = btn.getAttribute("data-set-ai");
          showToast(`AI boundary set to ${item.aiPolicy}`);
          render();
        });
      });

      const copyBtn = document.getElementById("copy-proof-btn");
      if (copyBtn) {
        copyBtn.addEventListener("click", () => {
          if (navigator.clipboard) navigator.clipboard.writeText(proof.text).catch(() => {});
          showToast(`Copied ${state.exportFormat.toUpperCase()} (${proof.strippedCount} fields stripped)`);
        });
      }

      const qBib = document.getElementById("quick-copy-bib");
      if (qBib) {
        qBib.addEventListener("click", () => {
          state.exportFormat = "bibtex";
          showToast(`Copied @article{${item.citekey}}`);
          render();
        });
      }
      const qMd = document.getElementById("quick-copy-md");
      if (qMd) {
        qMd.addEventListener("click", () => {
          state.exportFormat = "markdown";
          showToast(`Prepared Obsidian note for ${item.citekey}`);
          render();
        });
      }

      const aiBtn = document.getElementById("toggle-ai-btn");
      if (aiBtn) {
        aiBtn.addEventListener("click", () => {
          state.aiOpen = !state.aiOpen;
          render();
        });
      }

      const themeBtn = document.getElementById("toggle-theme-btn");
      if (themeBtn) {
        themeBtn.addEventListener("click", () => {
          const cur = document.documentElement.getAttribute("data-theme");
          if (cur === "dark") {
            document.documentElement.removeAttribute("data-theme");
          } else {
            document.documentElement.setAttribute("data-theme", "dark");
          }
          render();
        });
      }

      const aiForm = document.getElementById("ai-form");
      if (aiForm) {
        aiForm.addEventListener("submit", (e) => {
          e.preventDefault();
          const inp = document.getElementById("ai-input");
          const q = inp?.value?.trim();
          if (!q) return;
          const modelLabel = item.aiPolicy === "local_ollama" ? "Ollama (llama3.3)" : "Gemini 3.8 Flash";
          state.aiMessages.push({ role: "You", text: q });
          state.aiMessages.push({
            role: modelLabel,
            text: `Grounded in [${item.citekey}]: ${item.notes || item.abstract}`
          });
          render();
        });
      }

      const palBtn = document.getElementById("open-palette-btn");
      if (palBtn) {
        palBtn.addEventListener("click", () => {
          state.paletteOpen = true;
          render();
          document.getElementById("palette-input")?.focus();
        });
      }

      const backdrop = document.getElementById("palette-backdrop");
      if (backdrop) {
        backdrop.addEventListener("click", (e) => {
          if (e.target === backdrop) {
            state.paletteOpen = false;
            render();
          }
        });
      }

      document.querySelectorAll("[data-cmd]").forEach((btn) => {
        btn.addEventListener("click", () => {
          const cmd = btn.getAttribute("data-cmd");
          state.paletteOpen = false;
          if (cmd === "copy-bib") showToast(`Copied BibTeX for ${item.citekey}`);
          if (cmd === "toggle-reader") state.view = state.view === "library" ? "reader" : "library";
          if (cmd === "toggle-ai") state.aiOpen = !state.aiOpen;
          if (cmd === "toggle-theme") {
            const cur = document.documentElement.getAttribute("data-theme");
            if (cur === "dark") document.documentElement.removeAttribute("data-theme");
            else document.documentElement.setAttribute("data-theme", "dark");
          }
          render();
        });
      });

      document.querySelectorAll("[data-jump-item]").forEach((btn) => {
        btn.addEventListener("click", () => {
          state.selectedKey = btn.getAttribute("data-jump-item");
          state.paletteOpen = false;
          render();
        });
      });
    }

    window.addEventListener("keydown", (e) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        state.paletteOpen = !state.paletteOpen;
        render();
        if (state.paletteOpen) {
          document.getElementById("palette-input")?.focus();
        }
      } else if (e.key === "Escape" && state.paletteOpen) {
        state.paletteOpen = false;
        render();
      }
    });

    render();
  }

  window.QuirePrototype = { createQuireApp };
})();
