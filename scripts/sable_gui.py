#!/usr/bin/env python3
"""Tkinter prototype for Sable's keygen / encrypt / decrypt / verify CLI.

This is a small desktop prototype, not an audited product UI. It shells out to a
Sable release binary with argument lists (no shell), passes passphrases through a
short-lived private file, and reports the CLI output. Never use real secrets here.

Run:
    python scripts/sable_gui.py --binary target/repro-a/release/sable.exe
    python scripts/sable_gui.py --self-test
"""

from __future__ import annotations

import argparse
import getpass
import os
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
WARNING = (
    "Prototip arayüz · bağımsız denetim yok · üretimde veya gerçek sırlarla kullanmayın.\n"
    "Format-Frozen, Unaudited. İşlemler Sable CLI'sına argüman listesiyle aktarılır."
)


def build_commands(binary: str) -> dict[str, list[str]]:
    """Return the fixed CLI argument prefixes used by the GUI (pure helper)."""
    return {
        "keygen": [binary, "keygen"],
        "encrypt": [binary, "encrypt"],
        "decrypt": [binary, "decrypt"],
        "verify": [binary, "verify"],
    }


class SableGui:
    def __init__(self, root, binary: pathlib.Path, start_dir: pathlib.Path) -> None:
        import tkinter as tk
        from tkinter import ttk

        self.tk = tk
        self.ttk = ttk
        self.root = root
        self.binary = binary
        self.start_dir = start_dir
        root.title("Sable GUI — prototype")
        root.geometry("760x560")
        root.minsize(680, 500)

        banner = tk.Label(
            root, text=WARNING, justify="left", background="#17324d", foreground="white",
            padx=12, pady=8, wraplength=720,
        )
        banner.pack(fill="x")

        top = ttk.Frame(root, padding=(10, 8))
        top.pack(fill="x")
        ttk.Label(top, text="Sable binary:").pack(side="left")
        self.binary_var = tk.StringVar(value=str(binary))
        ttk.Entry(top, textvariable=self.binary_var, width=70).pack(side="left", padx=6, fill="x", expand=True)
        ttk.Button(top, text="Gözat…", command=self._pick_binary).pack(side="left")

        self.tabs = ttk.Notebook(root)
        self.tabs.pack(fill="both", expand=True, padx=10, pady=(0, 8))
        self._build_keygen()
        self._build_encrypt()
        self._build_decrypt()
        self._build_verify()

        log_frame = ttk.LabelFrame(root, text="Çıktı", padding=6)
        log_frame.pack(fill="both", expand=False, padx=10, pady=(0, 10))
        self.log = tk.Text(log_frame, height=8, wrap="word", state="disabled")
        self.log.pack(fill="both", expand=True)

    def _pick_binary(self) -> None:
        from tkinter import filedialog

        path = filedialog.askopenfilename(
            initialdir=str(self.start_dir), filetypes=[("Sable", "sable*"), ("All", "*")]
        )
        if path:
            self.binary_var.set(path)

    def _browse(self, var) -> None:
        from tkinter import filedialog

        path = filedialog.askopenfilename(initialdir=str(self.start_dir))
        if path:
            var.set(path)

    def _browse_save(self, var, suffix: str) -> None:
        from tkinter import filedialog

        path = filedialog.asksaveasfilename(initialdir=str(self.start_dir), defaultextension=suffix)
        if path:
            var.set(path)

    def _entry(self, parent, row: int, label: str, var, browse=None, save_suffix: str | None = None, secret: bool = False) -> None:
        self.ttk.Label(parent, text=label).grid(row=row, column=0, sticky="w", padx=(0, 6), pady=4)
        entry = self.ttk.Entry(parent, textvariable=var, width=56, show="*" if secret else "")
        entry.grid(row=row, column=1, sticky="ew", pady=4)
        if save_suffix:
            self.ttk.Button(parent, text="Kaydet…", command=lambda: self._browse_save(var, save_suffix)).grid(row=row, column=2, padx=(6, 0))
        elif browse:
            self.ttk.Button(parent, text="Gözat…", command=lambda: self._browse(var)).grid(row=row, column=2, padx=(6, 0))

    def _page(self, title: str):
        frame = self.ttk.Frame(self.tabs, padding=12)
        frame.columnconfigure(1, weight=1)
        self.tabs.add(frame, text=title)
        return frame

    def _build_keygen(self) -> None:
        page = self._page("Anahtar üret")
        self.kg_key = self.tk.StringVar()
        self.kg_pass = self.tk.StringVar()
        self._entry(page, 0, "Gizli anahtar (.sdrk):", self.kg_key, save_suffix=".sdrk")
        self._entry(page, 1, "Parola (en az 12 karakter):", self.kg_pass, secret=True)
        self.ttk.Label(
            page,
            text="Parola dosyaya yazılmaz; yalnızca geçici ve özel bir dosyayla CLI'ya iletilir.\n"
                 "Oluşan .sdrpub ortak anahtarını alıcılara güvenilir kanaldan iletin.",
            justify="left",
        ).grid(row=2, column=0, columnspan=3, sticky="w", pady=(8, 4))
        self.ttk.Button(page, text="Anahtar üret", command=self._keygen).grid(row=3, column=0, sticky="w", pady=8)

    def _build_encrypt(self) -> None:
        page = self._page("Şifrele")
        self.en_in = self.tk.StringVar()
        self.en_pub = self.tk.StringVar()
        self.en_out = self.tk.StringVar()
        self._entry(page, 0, "Düz metin dosyası:", self.en_in, browse=True)
        self._entry(page, 1, "Alıcı ortak anahtarı (.sdrpub):", self.en_pub, browse=True)
        self._entry(page, 2, "Çıktı (.sdr):", self.en_out, save_suffix=".sdr")
        self.ttk.Label(page, text="Bu prototip imzasız v2 konteyner üretir. Gönderen güvencesi için CLI'da --sign kullanın.", justify="left").grid(row=3, column=0, columnspan=3, sticky="w", pady=(8, 4))
        self.ttk.Button(page, text="Şifrele", command=self._encrypt).grid(row=4, column=0, sticky="w", pady=8)

    def _build_decrypt(self) -> None:
        page = self._page("Çöz")
        self.de_in = self.tk.StringVar()
        self.de_key = self.tk.StringVar()
        self.de_pass = self.tk.StringVar()
        self.de_out = self.tk.StringVar()
        self._entry(page, 0, "Şifreli dosya (.sdr):", self.de_in, browse=True)
        self._entry(page, 1, "Gizli anahtar (.sdrk):", self.de_key, browse=True)
        self._entry(page, 2, "Parola:", self.de_pass, secret=True)
        self._entry(page, 3, "Çıktı dosyası:", self.de_out, save_suffix=".dec")
        self.ttk.Button(page, text="Çöz", command=self._decrypt).grid(row=4, column=0, sticky="w", pady=8)

    def _build_verify(self) -> None:
        page = self._page("Doğrula")
        self.ve_in = self.tk.StringVar()
        self.ve_from = self.tk.StringVar()
        self._entry(page, 0, "Sable konteyneri (.sdr):", self.ve_in, browse=True)
        self._entry(page, 1, "Beklenen imza ortak anahtarı (isteğe bağlı):", self.ve_from, browse=True)
        self.ttk.Label(page, text="Yalnızca v2 imzasını doğrular; parola veya gizli anahtar gerekmez. --from verilirse eşleşme zorunludur.", justify="left").grid(row=2, column=0, columnspan=3, sticky="w", pady=(8, 4))
        self.ttk.Button(page, text="Doğrula", command=self._verify).grid(row=3, column=0, sticky="w", pady=8)

    def _append(self, text: str) -> None:
        self.log.configure(state="normal")
        self.log.insert("end", text + "\n")
        self.log.see("end")
        self.log.configure(state="disabled")
        self.root.update_idletasks()

    def _run(self, cmd: list[str], passphrase: str | None = None) -> None:
        exe = pathlib.Path(self.binary_var.get().strip())
        if not exe.is_file():
            self._append(f"Hata: Sable binary bulunamadı: {exe}")
            return
        env = os.environ.copy()
        temp_path: pathlib.Path | None = None
        try:
            if passphrase is not None:
                fd, name = tempfile.mkstemp(prefix="sable-gui-pass-", suffix=".txt")
                temp_path = pathlib.Path(name)
                os.close(fd)
                if os.name == "nt":
                    restricted = subprocess.run(
                        ["icacls", str(temp_path), "/inheritance:r", "/grant:r", f"{getpass.getuser()}:F"],
                        capture_output=True, text=True,
                    )
                    if restricted.returncode != 0:
                        self._append("Hata: geçici parola dosyasının ACL'si kısıtlanamadı: " + restricted.stderr.strip())
                        return
                else:
                    temp_path.chmod(0o600)
                with temp_path.open("w", encoding="utf-8", newline="\n") as handle:
                    handle.write(passphrase + "\n")
                cmd = list(cmd) + ["--passphrase-file", str(temp_path)]
            cmd[0] = str(exe)
            self._append("$ " + " ".join(("<binary>" if i == 0 else arg) for i, arg in enumerate(cmd)))
            result = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
            if result.stdout.strip():
                self._append(result.stdout.strip())
            if result.stderr.strip():
                self._append(result.stderr.strip())
            self._append("Tamamlandı." if result.returncode == 0 else f"Başarısız (çıkış {result.returncode}).")
        except OSError as error:
            self._append(f"Çalıştırma hatası: {error}")
        finally:
            if temp_path is not None:
                temp_path.unlink(missing_ok=True)

    def _keygen(self) -> None:
        key = self.kg_key.get().strip()
        password = self.kg_pass.get()
        if not key or not password:
            self._append("Hata: anahtar yolu ve parola gerekli.")
            return
        if len(password) < 12:
            self._append("Hata: parola en az 12 karakter olmalı.")
            return
        if not key.lower().endswith(".sdrk"):
            key += ".sdrk"
        self._run([str(self.binary), "keygen", "--out", key], passphrase=password)

    def _encrypt(self) -> None:
        plain, pub, out = self.en_in.get().strip(), self.en_pub.get().strip(), self.en_out.get().strip()
        if not plain or not pub or not out:
            self._append("Hata: girdi, alıcı anahtarı ve çıktı gerekli.")
            return
        self._run([str(self.binary), "encrypt", plain, "--to", pub, "--output", out])

    def _decrypt(self) -> None:
        enc, key, out, password = self.de_in.get().strip(), self.de_key.get().strip(), self.de_out.get().strip(), self.de_pass.get()
        if not enc or not key or not out or not password:
            self._append("Hata: girdi, gizli anahtar, parola ve çıktı gerekli.")
            return
        self._run([str(self.binary), "decrypt", enc, "--key", key, "--output", out], passphrase=password)

    def _verify(self) -> None:
        enc, sender = self.ve_in.get().strip(), self.ve_from.get().strip()
        if not enc:
            self._append("Hata: konteyner yolu gerekli.")
            return
        cmd = [str(self.binary), "verify", enc]
        if sender:
            cmd += ["--from", sender]
        self._run(cmd)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default=str(ROOT / "target" / "repro-a" / "release" / ("sable.exe" if os.name == "nt" else "sable")))
    parser.add_argument("--self-test", action="store_true", help="check imports and command prefixes without opening a window")
    args = parser.parse_args()
    if args.self_test:
        import tkinter  # noqa: F401

        commands = build_commands(args.binary)
        assert commands["encrypt"][0] == args.binary and commands["keygen"][1] == "keygen"
        print("sable_gui self-test OK: tkinter imports and command prefixes are valid")
        return 0
    import tkinter as tk

    root = tk.Tk()
    SableGui(root, pathlib.Path(args.binary), ROOT)
    root.mainloop()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
