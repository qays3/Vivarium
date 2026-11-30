const Api = (() => {
  const base = "";

  async function request(path, options = {}) {
    const response = await fetch(base + path, {
      credentials: "same-origin",
      headers: { "content-type": "application/json", ...(options.headers || {}) },
      ...options,
    });
    if (!response.ok) {
      const detail = await response.json().catch(() => ({ error: response.statusText }));
      throw new Error(detail.error || response.statusText);
    }
    return response.status === 204 ? null : response.json();
  }

  return {
    health: () => request("/api/health"),
    profiles: () => request("/api/profiles"),
    runs: () => request("/api/runs"),
    run: (id) => request(`/api/runs/${encodeURIComponent(id)}`),
    startRun: (body) => request("/api/runs", { method: "POST", body: JSON.stringify(body) }),
    stopRun: (id) => request(`/api/runs/${encodeURIComponent(id)}/stop`, { method: "POST" }),
    labs: () => request("/api/labs"),
    rules: () => request("/api/rules"),
    ruleSources: () => request("/api/rules/sources"),
    installRules: (id) => request(`/api/rules/${encodeURIComponent(id)}/install`, { method: "POST" }),
    removeRules: (id) => request(`/api/rules/${encodeURIComponent(id)}`, { method: "DELETE" }),
    destroyLab: (id) => request(`/api/labs/${encodeURIComponent(id)}`, { method: "DELETE" }),
    events: (id, onEvent) => {
      const stream = new EventSource(`/api/runs/${encodeURIComponent(id)}/events`);
      stream.onmessage = (message) => onEvent(JSON.parse(message.data));
      return stream;
    },
  };
})();
