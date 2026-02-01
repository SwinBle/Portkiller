import { Search, RefreshCw, X, Minus, Square, Languages, Smartphone } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { cn } from "../../lib/utils";
import { Button } from "../ui/button";
import { useTranslation } from "../../i18n/LanguageContext";

type Category = "all" | "favorites" | "watched" | "dangerous";

interface HeaderProps {
    search: string;
    refreshing: boolean;
    category: Category;
    portsCount: number;
    favoritesCount: number;
    watchedCount: number;
    dangerCount: number;
    onSearchChange: (value: string) => void;
    onRefresh: () => void;
    onCategoryChange: (category: Category) => void;
    onRemoteClick: () => void;
}

export function Header({
    search,
    refreshing,
    category,
    portsCount,
    favoritesCount,
    watchedCount,
    dangerCount,
    onSearchChange,
    onRefresh,
    onCategoryChange,
    onRemoteClick,
}: HeaderProps) {
    const appWindow = getCurrentWindow();
    const { t, language, setLanguage } = useTranslation();

    const filters: { key: Category; label: string; count: number }[] = [
        { key: "all", label: "ALL", count: portsCount },
        { key: "favorites", label: "FAV", count: favoritesCount },
        { key: "watched", label: "WATCH", count: watchedCount },
        { key: "dangerous", label: "RISK", count: dangerCount },
    ];

    return (
        <header className="h-16 flex items-center px-6 border-b border-border bg-background select-none">
            {/* Drag Region & Title */}
            <div data-tauri-drag-region className="flex items-center gap-6 h-full mr-8">
                <span className="text-xl font-bold tracking-tighter text-foreground">KILLERPORT</span>
            </div>

            {/* Filter Tabs */}
            <div className="flex items-center gap-1 h-full">
                {filters.map(({ key, label, count }) => (
                    <button
                        key={key}
                        onClick={() => onCategoryChange(key)}
                        className={cn(
                            "relative h-full flex items-center justify-center gap-2 px-4 transition-all duration-200 border-b-2",
                            category === key
                                ? "border-primary text-primary font-bold bg-primary/5"
                                : "border-transparent text-muted-foreground hover:text-foreground hover:bg-muted font-medium"
                        )}
                    >
                        <span>{label}</span>
                        {count > 0 && (
                            <span className={cn(
                                "text-[10px] leading-none px-1 py-0.5",
                                category === key ? "text-primary" : "text-muted-foreground"
                            )}>
                                {count}
                            </span>
                        )}
                    </button>
                ))}
            </div>

            {/* Spacer */}
            <div data-tauri-drag-region className="flex-1 h-full" />

            {/* Actions Area */}
            <div className="flex items-center gap-4">
                {/* Search */}
                <div className="relative group">
                    <Search size={14} className="absolute left-3 top-1/2 -translate-y-1/2 text-muted-foreground group-focus-within:text-primary transition-colors" />
                    <input
                        type="text"
                        className="w-48 bg-muted border border-transparent rounded-none py-2 pl-9 pr-8 text-sm text-foreground focus:outline-none focus:border-primary focus:bg-background transition-all placeholder:text-muted-foreground/50 font-mono"
                        placeholder="SEARCH_PID..."
                        value={search}
                        onChange={(e) => onSearchChange(e.target.value)}
                    />
                    {search && (
                        <button
                            onClick={() => onSearchChange("")}
                            className="absolute right-2 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground"
                        >
                            <X size={12} />
                        </button>
                    )}
                </div>

                {/* Refresh */}
                <Button
                    variant="outline"
                    size="icon"
                    onClick={onRefresh}
                    className={cn(
                        "rounded-none border-border hover:border-primary hover:text-primary transition-colors",
                        refreshing && "animate-spin text-primary border-primary"
                    )}
                >
                    <RefreshCw size={14} />
                </Button>



                {/* Remote Access */}
                <Button
                    variant="outline"
                    size="icon"
                    onClick={onRemoteClick}
                    className="rounded-none border-border hover:border-primary hover:text-primary transition-colors"
                >
                    <Smartphone size={14} />
                    <span className="sr-only">Remote Control</span>
                </Button>

                {/* Language Toggle */}
                <Button
                    variant="outline"
                    size="icon"
                    onClick={() => setLanguage(language === "en" ? "th" : "en")}
                    className="rounded-none border-border hover:border-primary hover:text-primary transition-colors"
                >
                    <Languages size={14} />
                    <span className="sr-only">{t("settings.language")}</span>
                </Button>

                {/* Window Controls */}
                <div className="flex items-center gap-1 pl-4 border-l border-border h-8">
                    <button className="p-2 text-muted-foreground hover:text-foreground transition-colors" onClick={() => appWindow.minimize()}>
                        <Minus size={14} />
                    </button>
                    <button className="p-2 text-muted-foreground hover:text-foreground transition-colors" onClick={() => appWindow.toggleMaximize()}>
                        <Square size={12} />
                    </button>
                    <button
                        className="p-2 text-muted-foreground hover:text-destructive transition-colors"
                        onClick={() => appWindow.hide()}
                        title="Close to Tray"
                    >
                        <X size={14} />
                    </button>
                </div>
            </div>
        </header>
    );
}
