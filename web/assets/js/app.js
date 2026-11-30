const App = (() => {
  const views = document.querySelectorAll(".view");
  const tabs = document.querySelectorAll(".tab");

  function show(name) {
    views.forEach((view) => view.classList.toggle("is-active", view.id === `view-${name}`));
    tabs.forEach((tab) => tab.classList.toggle("is-active", tab.dataset.view === name));
  }

  function settle(node, html) {
    node.dataset.skeleton = "false";
    node.innerHTML = html;
  }

  function escape(value) {
    return String(value).replace(/[&<>"']/g, (ch) => ({
      "&": "&amp;",
      "<": "&lt;",
      ">": "&gt;",
      '"': "&quot;",
      "'": "&#39;",
    })[ch]);
  }

  async function loadHealth() {
    const pill = document.getElementById("health");
    try {
      const report = await Api.health();
      const failed = report.checks.filter((check) => check.status === "fail").length;
      pill.dataset.skeleton = "false";
      pill.dataset.state = failed ? "fail" : "pass";
      pill.textContent = failed ? `${failed} blocking` : "host ready";
    } catch (err) {
      pill.dataset.skeleton = "false";
      pill.dataset.state = "fail";
      pill.textContent = "no answer";
    }
  }

  async function loadProfiles() {
    const list = document.getElementById("profiles-list");
    const select = document.getElementById("profile");
    try {
      const names = await Api.profiles();
      settle(list, names.map((n) => `<div class="event-row"><span>${escape(n)}</span></div>`).join(""));
      names.forEach((name) => {
        const option = document.createElement("option");
        option.value = name;
        option.textContent = name;
        select.appendChild(option);
      });
    } catch (err) {
      settle(list, `<p>${escape(err.message)}</p>`);
    }
  }

  async function loadLabs() {
    const node = document.getElementById("labs");
    try {
      const labs = await Api.labs();
      settle(node, labs.length ? labs.map((l) => `<div class="event-row">${escape(l)}</div>`).join("") : "<p>no labs running</p>");
    } catch (err) {
      settle(node, `<p>${escape(err.message)}</p>`);
    }
  }

  async function loadRuns() {
    const node = document.getElementById("runs");
    try {
      const runs = await Api.runs();
      settle(node, runs.length ? runs.map((r) => `<div class="event-row">${escape(r)}</div>`).join("") : "<p>no runs yet</p>");
    } catch (err) {
      settle(node, `<p>${escape(err.message)}</p>`);
    }
  }

  async function loadRules() {
    const installed = document.getElementById("rules-installed");
    const sources = document.getElementById("rules-sources");
    try {
      const packs = await Api.rules();
      settle(
        installed,
        packs.length
          ? packs
              .map(
                (p) =>
                  `<div class="event-row"><span class="cat">${escape(p.id)}</span><span>${p.files} files</span><span><button class="ghost" data-remove="${escape(p.id)}" type="button">remove</button></span></div>`
              )
              .join("")
          : "<p>no rule packs installed</p>"
      );
    } catch (err) {
      settle(installed, `<p>${escape(err.message)}</p>`);
    }
    try {
      const catalog = await Api.ruleSources();
      settle(
        sources,
        catalog
          .map(
            (s) =>
              `<div class="event-row"><span class="cat">${escape(s.id)}</span><span>${escape(s.title)}</span><span><button class="ghost" data-install="${escape(s.id)}" type="button">install</button></span></div>`
          )
          .join("")
      );
    } catch (err) {
      settle(sources, `<p>${escape(err.message)}</p>`);
    }
  }

  function wire() {
    document.getElementById("view-rules").addEventListener("click", async (event) => {
      const install = event.target.dataset.install;
      const remove = event.target.dataset.remove;
      if (!install && !remove) return;
      event.target.disabled = true;
      try {
        if (install) await Api.installRules(install);
        if (remove) await Api.removeRules(remove);
      } finally {
        document.getElementById("rules-installed").dataset.skeleton = "true";
        document.getElementById("rules-sources").dataset.skeleton = "true";
        loadRules();
      }
    });
    tabs.forEach((tab) => tab.addEventListener("click", () => show(tab.dataset.view)));
    document.getElementById("theme").addEventListener("click", () => {
      const root = document.documentElement;
      root.dataset.theme = root.dataset.theme === "light" ? "dark" : "light";
    });
    document.getElementById("submit-form").addEventListener("submit", async (event) => {
      event.preventDefault();
      const node = document.getElementById("run-events");
      node.dataset.skeleton = "true";
      show("run");
      try {
        const run = await Api.startRun({
          sample: document.getElementById("sample").value,
          profile: document.getElementById("profile").value || null,
          timeout_s: Number(document.getElementById("timeout").value),
          triage_only: document.getElementById("triage").checked,
        });
        settle(node, `<p>run ${escape(run.id)} started</p>`);
      } catch (err) {
        settle(node, `<p>${escape(err.message)}</p>`);
      }
    });
  }

  return {
    start() {
      wire();
      loadHealth();
      loadProfiles();
      loadLabs();
      loadRuns();
      loadRules();
    },
  };
})();

App.start();
