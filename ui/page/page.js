"use strict";

const button = document.getElementById("read");
const answer = document.getElementById("answer");

button.addEventListener("click", async () => {
  button.disabled = true;
  answer.textContent = "Reading. Windows asks for admin rights first.";
  try {
    const totals = await window.__TAURI__.core.invoke("read_totals");
    const gigabytes = (totals.on_disk / 1024 ** 3).toFixed(1);
    answer.textContent = `${totals.files.toLocaleString("en")} files, ${gigabytes} GB`;
  } catch (error) {
    answer.textContent = String(error);
  }
  button.disabled = false;
});
