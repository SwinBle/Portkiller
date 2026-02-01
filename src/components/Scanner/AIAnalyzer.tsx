import { useState } from "react";
import { PortInfo } from "../../types";
import { Bot, Sparkles, AlertTriangle, CheckCircle2 } from "lucide-react";
import { Button } from "../ui/button";

interface AIAnalyzerProps {
    port: PortInfo;
}

export function AIAnalyzer({ port }: AIAnalyzerProps) {
    const [analyzing, setAnalyzing] = useState(false);
    const [insight, setInsight] = useState<string | null>(null);

    const analyze = () => {
        setAnalyzing(true);
        setInsight(null);

        // Mock AI Delay
        setTimeout(() => {
            setAnalyzing(false);
            setInsight(generateMockInsight(port));
        }, 1500);
    };

    return (
        <div className="mt-4 p-4 rounded-lg border border-border bg-card/50">
            <div className="flex items-center justify-between mb-3">
                <h3 className="text-sm font-medium flex items-center gap-2">
                    <Bot size={16} className="text-purple-500" />
                    AI Diagnostics
                </h3>
                {!insight && !analyzing && (
                    <Button size="sm" variant="secondary" onClick={analyze} className="h-7 text-xs gap-1.5">
                        <Sparkles size={12} /> Analyze
                    </Button>
                )}
            </div>

            {analyzing && (
                <div className="flex items-center gap-3 text-sm text-muted-foreground animate-pulse">
                    <div className="w-4 h-4 border-2 border-purple-500 border-t-transparent rounded-full animate-spin" />
                    Analyzing process behavior...
                </div>
            )}

            {insight && (
                <div className="space-y-3 animate-in fade-in slide-in-from-bottom-2">
                    <div className="text-sm bg-purple-500/10 border border-purple-500/20 p-3 rounded-md text-foreground/90 leading-relaxed">
                        {insight}
                    </div>

                    <div className="flex gap-2">
                        {port.is_dangerous ? (
                             <div className="flex items-center gap-1.5 text-xs text-destructive bg-destructive/10 px-2 py-1 rounded">
                                <AlertTriangle size={12} /> High Risk
                             </div>
                        ) : (
                             <div className="flex items-center gap-1.5 text-xs text-green-500 bg-green-500/10 px-2 py-1 rounded">
                                <CheckCircle2 size={12} /> Safe
                             </div>
                        )}
                        <Button variant="ghost" size="sm" className="h-6 text-[10px] ml-auto" onClick={() => setInsight(null)}>
                            Clear
                        </Button>
                    </div>
                </div>
            )}
        </div>
    );
}

function generateMockInsight(port: PortInfo): string {
    const cmd = (port.command_line || "").toLowerCase();
    const name = port.process_name.toLowerCase();

    // 1. Deep Framework Detection (via Command Line)
    if (cmd.includes("vite")) return "This is a **Vite** development server. Fast, lightweight, and likely hosting a React or Vue frontend.";
    if (cmd.includes("next") && cmd.includes("start")) return "This is a **Next.js** production server.";
    if (cmd.includes("next") && cmd.includes("dev")) return "This is a **Next.js** development environment. It supports hot-reloading.";
    if (cmd.includes("create-react-app") || cmd.includes("react-scripts")) return "This is a standard **Create React App** dev server.";

    // Python Frameworks
    if (cmd.includes("manage.py") && cmd.includes("runserver")) return "This is a **Django** development server. Ensure your database is also running.";
    if (cmd.includes("uvicorn") || cmd.includes("gunicorn")) return "This is a modern **Python ASGI Server** (FastAPI/Django). Likely an API backend.";
    if (cmd.includes("flask") || cmd.includes("flask run")) return "This is a **Flask** micro-web framework server.";

    // Java / Enterprise
    if (cmd.includes("spring") || (cmd.includes("java") && cmd.includes("boot"))) return "This is a **Spring Boot** application. Heavy-duty Java backend.";
    if (cmd.includes("tomcat")) return "This is an **Apache Tomcat** server.";

    // Databases & Infrastructure
    if (name.includes("postgres") || cmd.includes("postgres")) return "This is your **PostgreSQL** database primary process. 🛑 Do not kill unless you want to stop the DB service.";
    if (name.includes("mysqld") || cmd.includes("mysql")) return "This is a **MySQL/MariaDB** database server.";
    if (name.includes("redis")) return "This is a **Redis** in-memory cache server.";
    if (name.includes("docker-proxy")) return `This is a **Docker Container** mapping. The actual process is inside a container. \n\nContainer ID: ${port.container_id ? port.container_id.substring(0, 12) : "Unknown"}`;

    // Browsers
    if (name.includes("chrome") || name.includes("msedge")) return "This is a web browser process. Killing it will close active tabs.";

    // System / Generic
    if (port.port === 80 || port.port === 443) return "This process is listening on a standard HTTP/HTTPS port. It might be a system web server (IIS, Apache, Nginx).";
    if (port.cpu_usage && port.cpu_usage > 10) return "⚠️ High CPU Usage detected (>10%). This process might be stuck in an infinite loop or performing heavy calculations.";
    if (port.is_protected) return "🛡️ This is a shielded **System Process**. KillerPort prevents you from modifying it to protect OS stability.";

    // Fallback with context
    if (cmd) return `This appears to be a custom process running: \`${cmd.substring(0, 50)}...\`.\n\nIt is serving traffic on port ${port.port}.`;

    return `Process **${port.process_name}** appears to be a standard user application running on port ${port.port}. No specific anomalies detected.`;
}
