(() => {
  const progress = document.querySelector('#verification-progress');
  if (progress) {
    const update = async () => {
      try {
        const response = await fetch('/reviews/github/progress', {cache: 'no-store'});
        if (response.redirected) return location.reload();
        if (response.ok) {
          const batch = await response.json();
          if (!batch) return location.replace('/reviews');
          progress.textContent = 'Verifying ' + batch.verified + ' of ' + batch.total + ' repositories';
        }
      } catch { /* The worker continues independently of this page. */ }
      setTimeout(update, 2000);
    };
    setTimeout(update, 1500);
  }
  const filter = document.querySelector("#repo-filter");
  if (filter) {
    const all = document.querySelector("#repo-all");
    const rows = [...document.querySelectorAll(".repo-options label")].map(label =>
      ({label, box: label.querySelector("input")}));
    const limit = 50;
    function refresh() {
      const query = filter.value.trim().toLowerCase();
      const visible = rows.filter(({label}) => {
        label.hidden = !label.textContent.toLowerCase().includes(query);
        return !label.hidden;
      });
      const count = rows.filter(({box}) => box.checked).length;
      const remaining = visible.filter(({box}) => !box.checked).length;
      const overflow = count + remaining > limit;
      for (const {box} of rows) box.disabled = !box.checked && count >= limit;
      all.disabled = !visible.length || overflow;
      all.textContent = (!remaining && visible.length ? "Clear" : "Select all") +
        (query ? " matching" : "") + " (" + visible.length + ")";
      all.onclick = () => {
        for (const {box} of visible) box.checked = remaining > 0;
        refresh();
      };
      document.querySelector("#selection").textContent = count + " of " + rows.length + " selected";
      const submit = filter.form.querySelector('#confirm-repos');
      if (submit) submit.disabled = count === 0;
    }
    filter.oninput = filter.form.onchange = refresh;
    refresh();
    all.hidden = false;
  }
  const install = document.querySelector("#install-github");
  if (install) install.onclick = () => {
    const start = document.querySelector("#start-link");
    window.addEventListener("focus", () => {
      start.requestSubmit();
    }, {once: true});
  };
  const button = document.querySelector('#copy-prompt');
  if (button) button.onclick = async () => {
    try {
      await navigator.clipboard.writeText(document.querySelector('#agent-prompt').textContent);
      button.textContent = 'Copied';
    } catch { button.textContent = 'Select and copy the prompt above'; }
  };
  const form = document.querySelector('#check-github');
  if (!form) return;
  const poll = async () => {
    try {
      const response = await fetch(form.action, {method: 'POST', credentials: 'same-origin'});
      const doc = new DOMParser().parseFromString(await response.text(), 'text/html');
      if (!response.ok || !doc.querySelector('#check-github')) {
        location.reload();
        return;
      }
    } catch { /* Retry temporary network failures. */ }
    setTimeout(poll, 8000);
  };
  setTimeout(poll, 8000);
})();
