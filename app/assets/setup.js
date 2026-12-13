(() => {
  const filter = document.querySelector("#repo-filter");
  if (filter) {
    const labels = [...document.querySelectorAll(".repo-options label")];
    filter.oninput = () => labels.forEach(label => {
      label.hidden = !label.textContent.toLowerCase().includes(filter.value.trim().toLowerCase());
    });
    filter.form.onchange = () => {
      const count = filter.form.querySelectorAll("input:checked").length;
      document.querySelector("#selection").textContent = count + " of 50 selected";
    };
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
