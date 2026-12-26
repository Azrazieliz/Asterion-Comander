import argparse
import tkinter as tk
from tkinter import ttk
from .state import State
from .transitions import transition, available_events

class StateApplication:
    def __init__(self, root, store=None):
        self.root = root
        self.store = store
        self.state = State() if store is None else store.read()
        root.title(APP_TITLE)
        root.minsize(480, 300)
        self.body = ttk.Frame(root, padding=24)
        self.body.pack(fill="both", expand=True)
        self.message = tk.StringVar()
        ttk.Label(root, textvariable=self.message, padding=(24, 0, 24, 12), wraplength=430).pack(fill="x")
        self.render()

    def send(self, event):
        try:
            self.state = transition(self.state, event) if self.store is None else self.store.send(event)
            self.message.set("")
        except Exception as error:
            self.message.set(str(error))
            if self.store is not None:
                self.state = self.store.read()
        self.render()

    def render(self):
        for widget in self.body.winfo_children():
            widget.destroy()
        scene = SCENES[self.state.state]
        ttk.Label(self.body, text=scene["title"], font=("TkDefaultFont", 20, "bold")).pack(anchor="w", pady=(0, 12))
        for key, value in self.state.to_record()["fields"].items():
            ttk.Label(self.body, text=f"{key.replace('_', ' ').title()}: {value}").pack(anchor="w", pady=2)
        available = set(available_events(self.state))
        for action in scene["actions"]:
            button = ttk.Button(self.body, text=action["label"], command=lambda event=action["event"]: self.send(event))
            button.pack(anchor="w", pady=5)
            if action["event"] not in available:
                button.state(["disabled"])
        if not scene["actions"]:
            ttk.Label(self.body, text="No further actions specified for this state.").pack(anchor="w", pady=8)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--database")
    args = parser.parse_args()
    store = None
    if args.database:
        from .store import StateStore
        store = StateStore(args.database)
    root = tk.Tk()
    StateApplication(root, store)
    root.mainloop()


if __name__ == "__main__":
    main()
