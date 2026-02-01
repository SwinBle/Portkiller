import * as React from "react";
import {
  Calculator,
  Calendar,
  CreditCard,
  Settings,
  Smile,
  User,
  Search,
  Command,
  LayoutDashboard,
  AppWindow,
  History,
  Laptop,
  Smartphone
} from "lucide-react";

import {
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
  CommandShortcut,
} from "../ui/command";

interface CommandPaletteProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onNavigate: (tab: "scanner" | "history" | "dashboard") => void;
  onOpenRemote: () => void;
}

export function CommandPalette({ open, onOpenChange, onNavigate, onOpenRemote }: CommandPaletteProps) {

  React.useEffect(() => {
    const down = (e: KeyboardEvent) => {
      if (e.key === "k" && (e.metaKey || e.ctrlKey)) {
        e.preventDefault();
        onOpenChange((open) => !open);
      }
    };

    document.addEventListener("keydown", down);
    return () => document.removeEventListener("keydown", down);
  }, [onOpenChange]);

  const runCommand = React.useCallback((command: () => unknown) => {
    onOpenChange(false);
    command();
  }, [onOpenChange]);

  return (
    <CommandDialog open={open} onOpenChange={onOpenChange}>
      <CommandInput placeholder="Type a command or search..." />
      <CommandList>
        <CommandEmpty>No results found.</CommandEmpty>
        <CommandGroup heading="Navigation">
          <CommandItem onSelect={() => runCommand(() => onNavigate("scanner"))}>
            <AppWindow className="mr-2 h-4 w-4" />
            <span>Scanner</span>
            <CommandShortcut>S</CommandShortcut>
          </CommandItem>
          <CommandItem onSelect={() => runCommand(() => onNavigate("dashboard"))}>
            <LayoutDashboard className="mr-2 h-4 w-4" />
            <span>Dashboard</span>
            <CommandShortcut>D</CommandShortcut>
          </CommandItem>
           <CommandItem onSelect={() => runCommand(() => onNavigate("history"))}>
            <History className="mr-2 h-4 w-4" />
            <span>History</span>
            <CommandShortcut>H</CommandShortcut>
          </CommandItem>
        </CommandGroup>
        <CommandSeparator />
        <CommandGroup heading="System">
          <CommandItem onSelect={() => runCommand(() => onOpenRemote())}>
             <Smartphone className="mr-2 h-4 w-4" />
             <span>Remote Control</span>
          </CommandItem>
          <CommandItem onSelect={() => runCommand(() => {
              document.body.classList.toggle("hacker");
              // Check if we need to force re-render or if CSS vars handle it automatically (they should).
              // Optionally play a sound effect here?
          })}>
            <Laptop className="mr-2 h-4 w-4" />
            <span>Toggle Hacker Mode</span>
          </CommandItem>
           <CommandItem onSelect={() => console.log("Settings not implemented via command yet")}>
            <Settings className="mr-2 h-4 w-4" />
            <span>Settings</span>
             <CommandShortcut>⌘S</CommandShortcut>
          </CommandItem>
        </CommandGroup>
      </CommandList>
    </CommandDialog>
  );
}
