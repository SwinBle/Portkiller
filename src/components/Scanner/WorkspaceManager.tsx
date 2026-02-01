import { useState, useEffect } from "react";
import { Button } from "../ui/button";
import { Input } from "../ui/input";
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogFooter, DialogDescription } from "../ui/dialog";
import { Plus, Trash2, Shield, Play } from "lucide-react";
import { Badge } from "../ui/badge";

interface WorkspaceProfile {
  id: string;
  name: string;
  whitelistedPorts: number[];
}

interface WorkspaceManagerProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onRunProfile: (whitelist: number[]) => void;
  currentWhitelist: number[];
}

export function WorkspaceManager({ open, onOpenChange, onRunProfile, currentWhitelist }: WorkspaceManagerProps) {
  const [profiles, setProfiles] = useState<WorkspaceProfile[]>(() => {
    const saved = localStorage.getItem("killerport_profiles");
    return saved ? JSON.parse(saved) : [
       { id: "1", name: "Default Cleanup", whitelistedPorts: [80, 443, 8080] } // Example
    ];
  });

  const [newProfileName, setNewProfileName] = useState("");
  const [isCreating, setIsCreating] = useState(false);

  useEffect(() => {
    localStorage.setItem("killerport_profiles", JSON.stringify(profiles));
  }, [profiles]);

  const handleCreate = () => {
    if (!newProfileName.trim()) return;
    const newProfile: WorkspaceProfile = {
      id: crypto.randomUUID(),
      name: newProfileName,
      // Create profile based on CURRENT valid numeric whitelist to be helpful
      whitelistedPorts: [...currentWhitelist]
    };
    setProfiles([...profiles, newProfile]);
    setNewProfileName("");
    setIsCreating(false);
  };

  const handleDelete = (id: string) => {
    setProfiles(profiles.filter(p => p.id !== id));
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[500px]">
        <DialogHeader>
          <DialogTitle>Workspace Profiles</DialogTitle>
          <DialogDescription>
            Define profiles to quickly clean up your environment. Running a profile keeps whitelisted ports and kills everything else.
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-4 py-4">
          {profiles.map(profile => (
            <div key={profile.id} className="flex items-center justify-between p-3 border rounded-lg bg-card/50 hover:bg-card transition-colors group">
               <div className="flex-1 min-w-0">
                  <h4 className="font-medium truncate flex items-center gap-2">
                    {profile.name}
                    <Badge variant="secondary" className="text-xs font-normal">
                      {profile.whitelistedPorts.length} protected
                    </Badge>
                  </h4>
                  <p className="text-xs text-muted-foreground truncate">
                    Keeps: {profile.whitelistedPorts.slice(0, 5).join(", ")}{profile.whitelistedPorts.length > 5 ? "..." : ""}
                  </p>
               </div>
               <div className="flex items-center gap-2">
                  <Button size="sm" variant="default" className="gap-2" onClick={() => {
                      onRunProfile(profile.whitelistedPorts);
                      onOpenChange(false);
                  }}>
                    <Play size={14} /> Run
                  </Button>
                  <Button size="sm" variant="ghost" className="text-muted-foreground hover:text-destructive" onClick={() => handleDelete(profile.id)}>
                    <Trash2 size={14} />
                  </Button>
               </div>
            </div>
          ))}

          {isCreating ? (
             <div className="flex items-center gap-2 p-2 border border-dashed rounded-lg animate-in fade-in zoom-in-95">
                <Input
                  placeholder="Profile Name (e.g. Frontend Dev)"
                  value={newProfileName}
                  onChange={e => setNewProfileName(e.target.value)}
                  className="h-9"
                  autoFocus
                  onKeyDown={e => e.key === "Enter" && handleCreate()}
                />
                <Button size="sm" onClick={handleCreate}>Save</Button>
                <Button size="sm" variant="ghost" onClick={() => setIsCreating(false)}>Cancel</Button>
             </div>
          ) : (
            <Button variant="outline" className="w-full border-dashed" onClick={() => setIsCreating(true)}>
              <Plus size={14} className="mr-2" />
              Create New Profile from Current Whitelist
            </Button>
          )}
        </div>
      </DialogContent>
    </Dialog>
  );
}
