// The window. Until Stage 6 of V3 it only reads the totals. The demo has its own start.js.

const button = document.createElement("button");
button.type = "button";
button.textContent = "Read C:";
const status = document.getElementById("status");
status.before(button);

button.addEventListener("click", async () => {
  button.disabled = true;
  status.textContent = "Reading. Windows asks for admin rights first.";
  try {
    const totals = await window.__TAURI__.core.invoke("read_totals");
    const gigabytes = (totals.on_disk / 1024 ** 3).toFixed(1);
    status.textContent = `${totals.files.toLocaleString("en")} files, ${gigabytes} GB`;
  } catch (error) {
    status.textContent = String(error);
  }
  button.disabled = false;
});
