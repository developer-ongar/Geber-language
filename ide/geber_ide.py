"""Geber Studio: a VS Code-inspired desktop IDE for Geber projects."""

from __future__ import annotations

import queue
import re
import subprocess
import sys
import threading
import tkinter as tk
from pathlib import Path
from tkinter import filedialog, messagebox, simpledialog, ttk


APP_NAME = "Geber Studio"
APP_VERSION = "0.2.0"
DEFAULT_CODE = '''program "Моя программа Geber"

start
    show "Привет из Geber Studio!"
    show "Измени этот код и нажми F5."
finish
'''
COLORS = {
    "window": "#1e1e1e", "panel": "#252526", "panel2": "#181818",
    "editor": "#1e1e1e", "border": "#343434", "text": "#d4d4d4",
    "muted": "#858585", "accent": "#007acc", "select": "#264f78",
}
def resource_path(relative: str) -> Path:
    base = Path(getattr(sys, "_MEIPASS", Path(__file__).resolve().parents[1]))
    return base / relative


class GeberStudio(tk.Tk):
    def __init__(self) -> None:
        super().__init__()
        self.title(f"{APP_NAME} — Geber")
        self.geometry("1320x850")
        self.minsize(980, 640)
        self.configure(bg=COLORS["window"])
        self.root_dir = Path.cwd()
        self.buffers: dict[str, dict] = {}
        self.counter = 0
        self.events: queue.Queue[tuple[str, str]] = queue.Queue()
        self.busy = False
        self._style()
        self._menu()
        self._layout()
        self.protocol("WM_DELETE_WINDOW", self._quit)
        self.new_file(initial=True)
        self.open_folder(self.root_dir, quiet=True)
        self.after(100, self._poll)

    def _style(self) -> None:
        style = ttk.Style(self)
        style.theme_use("clam")
        style.configure("TFrame", background=COLORS["window"])
        style.configure("Panel.TFrame", background=COLORS["panel"])
        style.configure("TLabel", background=COLORS["window"], foreground=COLORS["text"], font=("Segoe UI", 9))
        style.configure("Panel.TLabel", background=COLORS["panel"], foreground=COLORS["text"], font=("Segoe UI", 9))
        style.configure("Muted.TLabel", background=COLORS["panel"], foreground=COLORS["muted"], font=("Segoe UI", 8, "bold"))
        style.configure("TButton", background=COLORS["panel"], foreground=COLORS["text"], borderwidth=0, padding=(8, 5), font=("Segoe UI", 9))
        style.map("TButton", background=[("active", "#333333")], foreground=[("active", "white")])
        style.configure("Accent.TButton", background=COLORS["accent"], foreground="white", borderwidth=0, padding=(11, 6), font=("Segoe UI", 9, "bold"))
        style.map("Accent.TButton", background=[("active", "#1683d8"), ("disabled", "#17415d")])
        style.configure("TNotebook", background=COLORS["panel2"], borderwidth=0, tabmargins=(0, 0, 0, 0))
        style.configure("TNotebook.Tab", background=COLORS["panel2"], foreground="#999999", padding=(14, 7), borderwidth=0, font=("Segoe UI", 9))
        style.map("TNotebook.Tab", background=[("selected", COLORS["editor"])], foreground=[("selected", "#ffffff")])
        style.configure("Treeview", background=COLORS["panel"], fieldbackground=COLORS["panel"], foreground=COLORS["text"], borderwidth=0, rowheight=25, font=("Segoe UI", 9))
        style.map("Treeview", background=[("selected", "#094771")], foreground=[("selected", "white")])
        style.configure("Treeview.Heading", background=COLORS["panel"], foreground=COLORS["muted"])

    def _menu(self) -> None:
        menu = tk.Menu(self, bg=COLORS["panel"], fg=COLORS["text"], activebackground=COLORS["accent"], activeforeground="white", tearoff=False)
        file_menu = tk.Menu(menu, tearoff=False)
        file_menu.add_command(label="Новый файл                 Ctrl+N", command=self.new_file)
        file_menu.add_command(label="Открыть файл…              Ctrl+O", command=self.open_file)
        file_menu.add_command(label="Открыть папку проекта…", command=self.choose_folder)
        file_menu.add_separator()
        file_menu.add_command(label="Сохранить                   Ctrl+S", command=self.save_file)
        file_menu.add_command(label="Сохранить как…", command=self.save_as)
        file_menu.add_command(label="Закрыть вкладку              Ctrl+W", command=self.close_tab)
        file_menu.add_separator()
        file_menu.add_command(label="Выход", command=self.destroy)
        menu.add_cascade(label="Файл", menu=file_menu)
        run_menu = tk.Menu(menu, tearoff=False)
        run_menu.add_command(label="Запустить программу          F5", command=lambda: self.execute("run"))
        run_menu.add_command(label="Проверить синтаксис      Ctrl+Shift+B", command=lambda: self.execute("check"))
        menu.add_cascade(label="Запуск", menu=run_menu)
        help_menu = tk.Menu(menu, tearoff=False)
        help_menu.add_command(label="О Geber Studio", command=lambda: messagebox.showinfo(APP_NAME, f"{APP_NAME} {APP_VERSION}\nIDE для языка программирования Geber."))
        menu.add_cascade(label="Справка", menu=help_menu)
        self.config(menu=menu)

    def _layout(self) -> None:
        top = tk.Frame(self, bg="#323233", height=34)
        top.pack(fill="x")
        top.pack_propagate(False)
        tk.Label(top, text="◈", bg="#323233", fg="#42a5f5", font=("Segoe UI", 15, "bold")).pack(side="left", padx=(12, 8))
        tk.Label(top, text="Geber Studio", bg="#323233", fg="#cccccc", font=("Segoe UI", 9)).pack(side="left")
        self.project_title = tk.Label(top, text="", bg="#323233", fg="#888888", font=("Segoe UI", 9))
        self.project_title.pack(side="left", expand=True)

        toolbar = tk.Frame(self, bg=COLORS["panel"], height=42)
        toolbar.pack(fill="x")
        toolbar.pack_propagate(False)
        self._tool(toolbar, "＋ Новый", self.new_file)
        self._tool(toolbar, "▱ Открыть папку", self.choose_folder)
        self._tool(toolbar, "▣ Сохранить", self.save_file)
        tk.Frame(toolbar, width=1, bg=COLORS["border"]).pack(side="left", fill="y", padx=8, pady=8)
        self._tool(toolbar, "▶ Запустить  F5", lambda: self.execute("run"), accent=True)
        self._tool(toolbar, "✓ Проверить", lambda: self.execute("check"))

        body = tk.PanedWindow(self, orient="horizontal", sashwidth=4, bg=COLORS["window"], bd=0, relief="flat")
        body.pack(fill="both", expand=True)
        explorer = tk.Frame(body, bg=COLORS["panel"], width=235)
        explorer.pack_propagate(False)
        eh = tk.Frame(explorer, bg=COLORS["panel"])
        eh.pack(fill="x", padx=14, pady=(15, 8))
        tk.Label(eh, text="ПРОВОДНИК", bg=COLORS["panel"], fg="#bbbbbb", font=("Segoe UI", 8, "bold")).pack(side="left")
        tk.Button(eh, text="…", command=self.choose_folder, bg=COLORS["panel"], fg="#bbbbbb", relief="flat", activebackground="#3c3c3c", bd=0).pack(side="right")
        self.tree = ttk.Treeview(explorer, show="tree", selectmode="browse")
        self.tree.pack(fill="both", expand=True, padx=(7, 0), pady=(2, 10))
        self.tree.bind("<Double-1>", self._tree_open)
        body.add(explorer, minsize=170, width=235)

        work = tk.PanedWindow(body, orient="vertical", sashwidth=4, bg=COLORS["window"], bd=0, relief="flat")
        self.tabs = ttk.Notebook(work)
        self.tabs.bind("<<NotebookTabChanged>>", self._active_changed)
        work.add(self.tabs, minsize=260, stretch="always")

        self.bottom = ttk.Notebook(work, height=190)
        self.output = self._output_tab("ВЫВОД")
        self.problems = self._output_tab("ПРОБЛЕМЫ")
        self.terminal = self._terminal_tab()
        self.bottom.add(self.output["frame"], text="Вывод")
        self.bottom.add(self.problems["frame"], text="Проблемы")
        self.bottom.add(self.terminal["frame"], text="Терминал")
        work.add(self.bottom, minsize=115, height=210)
        body.add(work, minsize=540, stretch="always")

        status = tk.Frame(self, bg=COLORS["accent"], height=23)
        status.pack(fill="x", side="bottom")
        status.pack_propagate(False)
        tk.Label(status, text=" ◈ Geber", bg=COLORS["accent"], fg="white", font=("Segoe UI", 8)).pack(side="left", padx=5)
        self.status_text = tk.Label(status, text="Готово", bg=COLORS["accent"], fg="white", font=("Segoe UI", 8))
        self.status_text.pack(side="left", padx=14)
        self.position_label = tk.Label(status, text="Строка 1, столбец 1    UTF-8    Geber", bg=COLORS["accent"], fg="white", font=("Segoe UI", 8))
        self.position_label.pack(side="right", padx=9)
        self.bind_all("<Control-n>", lambda _e: self.new_file())
        self.bind_all("<Control-o>", lambda _e: self.open_file())
        self.bind_all("<Control-s>", lambda _e: self.save_file())
        self.bind_all("<Control-w>", lambda _e: self.close_tab())
        self.bind_all("<Control-Shift-B>", lambda _e: self.execute("check"))
        self.bind_all("<Control-f>", lambda _e: self.find_text())
        self.bind_all("<F5>", lambda _e: self.execute("run"))

    def _tool(self, parent, label, command, accent=False):
        ttk.Button(parent, text=label, command=command, style="Accent.TButton" if accent else "TButton").pack(side="left", padx=(9, 0), pady=5)

    def _output_tab(self, _title: str) -> dict:
        frame = tk.Frame(self.bottom if hasattr(self, "bottom") else self, bg=COLORS["panel2"])
        text = tk.Text(frame, bg=COLORS["panel2"], fg="#cccccc", insertbackground="white", font=("Cascadia Code", 10), relief="flat", bd=0, padx=12, pady=8, wrap="word")
        text.pack(fill="both", expand=True)
        text.configure(state="disabled")
        return {"frame": frame, "text": text}

    def _terminal_tab(self) -> dict:
        frame = tk.Frame(self.bottom, bg=COLORS["panel2"])
        output = tk.Text(frame, bg=COLORS["panel2"], fg="#cccccc", insertbackground="white", font=("Cascadia Code", 10), relief="flat", bd=0, padx=12, pady=8, wrap="word")
        output.pack(fill="both", expand=True)
        output.insert("end", "Терминал Windows · команды выполняются в папке проекта\n")
        output.configure(state="disabled")
        row = tk.Frame(frame, bg=COLORS["panel2"])
        row.pack(fill="x", padx=9, pady=(5, 9))
        tk.Label(row, text=">", bg=COLORS["panel2"], fg="#4ec9b0", font=("Cascadia Code", 11)).pack(side="left", padx=(0, 8))
        entry = tk.Entry(row, bg="#252526", fg="#dddddd", insertbackground="white", relief="flat", font=("Cascadia Code", 10))
        entry.pack(side="left", fill="x", expand=True, ipady=6)
        entry.bind("<Return>", self._terminal_submit)
        return {"frame": frame, "text": output, "entry": entry}

    def _terminal_submit(self, _event=None) -> None:
        command = self.terminal["entry"].get().strip()
        if not command:
            return
        self.terminal["entry"].delete(0, "end")
        box = self.terminal["text"]
        box.configure(state="normal")
        box.insert("end", f"\n> {command}\n")
        box.configure(state="disabled")
        box.see("end")
        threading.Thread(target=self._terminal_worker, args=(command,), daemon=True).start()

    def _terminal_worker(self, command: str) -> None:
        try:
            result = subprocess.run(command, cwd=self.root_dir, shell=True, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=120, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
            output = (result.stdout + result.stderr).rstrip() or f"Завершено с кодом {result.returncode}."
            self.events.put(("terminal", output))
        except subprocess.TimeoutExpired:
            self.events.put(("terminal", "Команда остановлена: время выполнения превысило 120 секунд."))
        except OSError as exc:
            self.events.put(("terminal", str(exc)))

    def _write_panel(self, panel: dict, content: str, error=False) -> None:
        box = panel["text"]
        box.configure(state="normal")
        box.delete("1.0", "end")
        box.insert("1.0", content.rstrip() or "Готово.")
        box.tag_configure("error", foreground="#f48771")
        if error:
            box.tag_add("error", "1.0", "end")
        box.configure(state="disabled")

    def _active_id(self) -> str | None:
        selected = self.tabs.select()
        return next((key for key, value in self.buffers.items() if str(value["frame"]) == selected), None)

    def _active_changed(self, _event=None) -> None:
        data = self.buffers.get(self._active_id() or "")
        if not data:
            return
        self._update_position()
        name = data["path"].name if data["path"] else "Без имени"
        self.title(f"{name}{' •' if data['dirty'] else ''} — {APP_NAME}")

    def _tree_add(self, parent: str, path: Path) -> None:
        try:
            children = sorted(path.iterdir(), key=lambda p: (p.is_file(), p.name.lower()))
        except OSError:
            return
        for child in children:
            if child.name in {".git", "target", "__pycache__", ".venv", "dist", "build"} or child.name.startswith("."):
                continue
            if child.is_dir():
                node = self.tree.insert(parent, "end", text=f"▸ {child.name}", open=False, values=(str(child),))
                self._tree_add(node, child)
            elif child.suffix.lower() in {".gbr", ".md", ".csv", ".toml", ".rs"}:
                icon = "◇" if child.suffix.lower() == ".gbr" else "·"
                self.tree.insert(parent, "end", text=f"{icon} {child.name}", values=(str(child),))

    def open_folder(self, folder: Path, quiet=False) -> None:
        folder = folder.resolve()
        if not folder.is_dir():
            return
        self.root_dir = folder
        for child in self.tree.get_children(""):
            self.tree.delete(child)
        root_node = self.tree.insert("", "end", text=folder.name.upper(), values=(str(folder),), open=True)
        self._tree_add(root_node, folder)
        self.project_title.configure(text=f"{folder.name}  ▾")
        if not quiet:
            self._set_status(f"Проект открыт: {folder}")

    def choose_folder(self) -> None:
        folder = filedialog.askdirectory(initialdir=self.root_dir)
        if folder:
            self.open_folder(Path(folder))

    def _tree_open(self, _event=None) -> None:
        selection = self.tree.selection()
        if not selection:
            return
        values = self.tree.item(selection[0], "values")
        if values:
            path = Path(values[0])
            if path.is_file():
                self.open_path(path)

    def _create_editor(self, code: str, path: Path | None) -> str:
        self.counter += 1
        key = str(path.resolve()) if path else f"untitled:{self.counter}"
        frame = tk.Frame(self.tabs, bg=COLORS["editor"])
        gutter = tk.Text(frame, width=4, padx=8, pady=12, takefocus=0, state="disabled", wrap="none", bg=COLORS["editor"], fg="#858585", font=("Cascadia Code", 11), relief="flat", bd=0, cursor="arrow")
        editor = tk.Text(frame, undo=True, wrap="none", padx=8, pady=12, bg=COLORS["editor"], fg=COLORS["text"], insertbackground="white", selectbackground=COLORS["select"], font=("Cascadia Code", 11), relief="flat", bd=0, tabs=(32,), spacing1=1, spacing3=1)
        scroll = ttk.Scrollbar(frame, orient="vertical", command=lambda *args: self._scroll_editor(key, *args))
        editor.configure(yscrollcommand=lambda first, last: self._scroll_update(key, first, last))
        gutter.grid(row=0, column=0, sticky="ns")
        editor.grid(row=0, column=1, sticky="nsew")
        scroll.grid(row=0, column=2, sticky="ns")
        frame.rowconfigure(0, weight=1)
        frame.columnconfigure(1, weight=1)
        editor.insert("1.0", code)
        editor.edit_modified(False)
        data = {"frame": frame, "editor": editor, "gutter": gutter, "scroll": scroll, "path": path, "dirty": False, "highlight_job": None}
        self.buffers[key] = data
        editor.bind("<<Modified>>", lambda _e, k=key: self._modified(k))
        editor.bind("<KeyRelease>", lambda _e, k=key: self._schedule_highlight(k))
        editor.bind("<ButtonRelease-1>", lambda _e: self._update_position())
        editor.bind("<KeyRelease>", lambda _e, k=key: (self._schedule_highlight(k), self._update_position()))
        editor.tag_configure("keyword", foreground="#569cd6")
        editor.tag_configure("string", foreground="#ce9178")
        editor.tag_configure("comment", foreground="#6a9955")
        editor.tag_configure("number", foreground="#b5cea8")
        editor.tag_configure("diagnostic", underline=True, foreground="#f48771")
        tab_name = path.name if path else f"Без имени {self.counter}"
        self.tabs.add(frame, text=tab_name)
        self.tabs.select(frame)
        editor.focus_set()
        self._highlight(key)
        return key

    def _modified(self, key: str) -> None:
        data = self.buffers.get(key)
        if not data:
            return
        editor = data["editor"]
        if editor.edit_modified():
            if not data["dirty"]:
                data["dirty"] = True
                self._update_tab(key)
            self._update_gutter(key)
            editor.edit_modified(False)

    def _update_tab(self, key: str) -> None:
        data = self.buffers.get(key)
        if not data:
            return
        label = data["path"].name if data["path"] else f"Без имени {key.split(':')[-1]}"
        self.tabs.tab(data["frame"], text=label + (" ●" if data["dirty"] else ""))

    def _update_gutter(self, key: str) -> None:
        data = self.buffers.get(key)
        if not data:
            return
        editor, gutter = data["editor"], data["gutter"]
        line_count = int(editor.index("end-1c").split(".")[0])
        gutter.configure(state="normal")
        gutter.delete("1.0", "end")
        gutter.insert("1.0", "\n".join(str(i) for i in range(1, line_count + 1)))
        gutter.configure(state="disabled")
        gutter.yview_moveto(editor.yview()[0])

    def _scroll_editor(self, key: str, *args) -> None:
        data = self.buffers.get(key)
        if data:
            data["editor"].yview(*args)
            data["gutter"].yview(*args)

    def _scroll_update(self, key: str, first, last) -> None:
        data = self.buffers.get(key)
        if data:
            data["scroll"].set(first, last)
            data["gutter"].yview_moveto(first)

    def _schedule_highlight(self, key: str) -> None:
        data = self.buffers.get(key)
        if data:
            if data["highlight_job"]:
                self.after_cancel(data["highlight_job"])
            data["highlight_job"] = self.after(90, lambda: self._highlight(key))

    def _highlight(self, key: str) -> None:
        data = self.buffers.get(key)
        if not data:
            return
        editor = data["editor"]
        data["highlight_job"] = None
        for tag in ("keyword", "string", "comment", "number"):
            editor.tag_remove(tag, "1.0", "end")
        source = editor.get("1.0", "end-1c")
        patterns = [
            ("keyword", r"\b(?:program|start|show|finish)\b"),
            ("string", r'"(?:\\.|[^"\\])*"'),
            ("comment", r"#.*$"),
            ("number", r"\b\d+(?:\.\d+)?\b"),
        ]
        for tag, pattern in patterns:
            for match in re.finditer(pattern, source, re.MULTILINE):
                editor.tag_add(tag, f"1.0+{match.start()}c", f"1.0+{match.end()}c")
        self._update_gutter(key)

    def _update_position(self) -> None:
        key = self._active_id()
        data = self.buffers.get(key or "")
        if data:
            line, column = data["editor"].index("insert").split(".")
            self.position_label.configure(text=f"Строка {line}, столбец {int(column) + 1}    UTF-8    Geber")

    def new_file(self, initial=False) -> None:
        self._create_editor(DEFAULT_CODE if initial else "", None)
        self._set_status("Новый файл")

    def open_file(self) -> None:
        name = filedialog.askopenfilename(initialdir=self.root_dir, filetypes=[("Geber", "*.gbr"), ("Все файлы", "*.*")])
        if name:
            self.open_path(Path(name))

    def open_path(self, path: Path) -> None:
        path = path.resolve()
        key = str(path)
        if key in self.buffers:
            self.tabs.select(self.buffers[key]["frame"])
            return
        try:
            code = path.read_text(encoding="utf-8")
        except (OSError, UnicodeError) as exc:
            messagebox.showerror("Открытие файла", str(exc))
            return
        self._create_editor(code, path)
        self._set_status(f"Открыт файл: {path.name}")

    def save_file(self) -> str | None:
        key = self._active_id()
        data = self.buffers.get(key or "")
        if not data:
            return None
        if data["path"] is None:
            return self.save_as()
        return self._write_file(key, data["path"])

    def save_as(self) -> str | None:
        key = self._active_id()
        data = self.buffers.get(key or "")
        if not data:
            return None
        name = filedialog.asksaveasfilename(initialdir=self.root_dir, defaultextension=".gbr", filetypes=[("Geber", "*.gbr")])
        if not name:
            return None
        path = Path(name).resolve()
        old = key
        existing = str(path)
        if existing in self.buffers and existing != old:
            messagebox.showwarning("Сохранение", "Этот файл уже открыт в другой вкладке.")
            return None
        self.buffers.pop(old, None)
        data["path"] = path
        self.buffers[existing] = data
        self.tabs.tab(data["frame"], text=path.name)
        return self._write_file(existing, path)

    def _write_file(self, key: str, path: Path) -> str | None:
        data = self.buffers[key]
        try:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(data["editor"].get("1.0", "end-1c") + "\n", encoding="utf-8")
        except OSError as exc:
            messagebox.showerror("Сохранение файла", str(exc))
            return None
        data["dirty"] = False
        self._update_tab(key)
        return str(path)

    def close_tab(self) -> None:
        key = self._active_id()
        if not key:
            return
        data = self.buffers[key]
        if data["dirty"]:
            answer = messagebox.askyesnocancel("Несохранённые изменения", "Сохранить изменения перед закрытием вкладки?")
            if answer is None:
                return
            if answer and not self.save_file():
                return
            key = self._active_id() or key
            data = self.buffers.get(key, data)
        self.tabs.forget(data["frame"])
        self.buffers.pop(key, None)
        if not self.buffers:
            self.new_file()

    def find_text(self) -> None:
        key = self._active_id()
        data = self.buffers.get(key or "")
        if not data:
            return
        query = simpledialog.askstring("Найти", "Текст для поиска:", parent=self)
        if not query:
            return
        editor = data["editor"]
        start = editor.index("insert")
        found = editor.search(query, start, stopindex="end", nocase=True)
        if not found:
            found = editor.search(query, "1.0", stopindex=start, nocase=True)
        if found:
            end = f"{found}+{len(query)}c"
            editor.tag_remove("searchhit", "1.0", "end")
            editor.tag_configure("searchhit", background="#613a00", foreground="white")
            editor.tag_add("searchhit", found, end)
            editor.mark_set("insert", end)
            editor.see(found)
            self._set_status(f"Найдено: {query}")
        else:
            self._set_status(f"Не найдено: {query}")

    def _quit(self) -> None:
        for key in list(self.buffers):
            data = self.buffers.get(key)
            if not data or not data["dirty"]:
                continue
            name = data["path"].name if data["path"] else "Без имени"
            answer = messagebox.askyesnocancel("Несохранённые изменения", f"Сохранить изменения в файле «{name}»?")
            if answer is None:
                return
            if answer:
                self.tabs.select(data["frame"])
                if not self.save_file():
                    return
        self.destroy()

    def execute(self, action: str) -> None:
        if self.busy:
            return
        key = self._active_id()
        data = self.buffers.get(key or "")
        if not data:
            return
        source = self.save_file()
        if not source:
            return
        self.busy = True
        label = "Проверка" if action == "check" else "Запуск"
        self._set_status(f"{label} программы Geber…")
        self.bottom.select(self.output["frame"])
        self._write_panel(self.output, f"{label} программы: {source}")
        threading.Thread(target=self._worker, args=(action, Path(source)), daemon=True).start()

    def _compiler_command(self, action: str, source: Path) -> tuple[list[str], Path]:
        bundled = resource_path("compiler/geber.exe")
        if bundled.is_file():
            return [str(bundled), action, str(source)], self.root_dir
        dev_binary = Path(__file__).resolve().parents[1] / "compiler" / "target" / "release" / "geber.exe"
        if dev_binary.is_file():
            return [str(dev_binary), action, str(source)], self.root_dir
        manifest = Path(__file__).resolve().parents[1] / "compiler" / "Cargo.toml"
        return ["cargo", "run", "--quiet", "--manifest-path", str(manifest), "--", action, str(source)], manifest.parent.parent

    def _worker(self, action: str, source: Path) -> None:
        command, cwd = self._compiler_command(action, source)
        try:
            result = subprocess.run(command, cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=180, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
            text = (result.stdout + result.stderr).strip() or ("Geber: синтаксис корректен." if action == "check" and result.returncode == 0 else "Программа завершилась без вывода.")
            self.events.put(("ok" if result.returncode == 0 else "error", text))
        except FileNotFoundError:
            self.events.put(("error", "Компилятор Geber не найден. Установите Rust для сборки из исходников либо запустите установленную сборку IDE."))
        except subprocess.TimeoutExpired:
            self.events.put(("error", "Компилятор превысил время ожидания (180 секунд)."))
        except OSError as exc:
            self.events.put(("error", f"Не удалось запустить Geber: {exc}"))

    def _poll(self) -> None:
        try:
            kind, text = self.events.get_nowait()
        except queue.Empty:
            self.after(100, self._poll)
            return
        if kind == "terminal":
            box = self.terminal["text"]
            box.configure(state="normal")
            box.insert("end", text + "\n")
            box.configure(state="disabled")
            box.see("end")
            self.bottom.select(self.terminal["frame"])
            self.after(100, self._poll)
            return
        self.busy = False
        self._write_panel(self.output, text, error=(kind == "error"))
        self._write_panel(self.problems, text if kind == "error" else "Ошибок не обнаружено.", error=(kind == "error"))
        self.bottom.select(self.problems["frame"] if kind == "error" else self.output["frame"])
        self._set_status("Готово" if kind == "ok" else "Ошибка компиляции")
        self.after(100, self._poll)

    def _set_status(self, text: str) -> None:
        self.status_text.configure(text=text)


if __name__ == "__main__":
    GeberStudio().mainloop()
