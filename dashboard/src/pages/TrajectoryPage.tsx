import { useEffect, useState, useRef } from "react"
import { useQuery } from "@tanstack/react-query"
import { 
    Activity,
    Clock, 
    Maximize2, 
    Waves,
    Terminal,
    ArrowRight,
    Database,
    AlertCircle,
    Sparkles
} from "lucide-react"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Badge } from "@/components/ui/badge"
import { ScrollArea } from "@/components/ui/scroll-area"
import { fetchAgentRuns, fetchAgentRunById, fetchCollections } from "@/lib/api"

interface TrajectoryPoint {
    id: string;
    x: number;
    y: number;
    timestamp: number;
    metadata: any;
}

interface RunStep {
    x: number;
    y: number;
    timestamp: number;
    metadata: any;
}

interface AgentRun {
    session_id: string;
    task_description: string;
    status: string;
    steps: RunStep[];
    created_at: number;
    completed_at?: number;
    total_latency_ms: number;
    lyapunov_stability: number;
    trust_score: number;
}

function looksHyperbolic(metric = "", name = ""): boolean {
    return ["lorentz", "poincare", "hybrid"].includes(metric.toLowerCase()) || /cognitive|memory/i.test(name);
}

export function TrajectoryPage() {
    const { data: found } = useQuery({ queryKey: ["collections"], queryFn: fetchCollections });
    const collections: any[] = found ?? [];
    const [chosen, setSelectedCollection] = useState<string>("");
    const selectedCollection: string = chosen || (collections.find(c => looksHyperbolic(c.metric, c.name)) ?? collections[0])?.name || "";
    const [allPoints, setAllPoints] = useState<TrajectoryPoint[]>([]);
    const [visiblePointsCount, setVisiblePointsCount] = useState(0);
    const { data: runs = [], refetch: reloadRuns } = useQuery<AgentRun[]>({ queryKey: ["agent-runs"], queryFn: fetchAgentRuns });
    const [selectedRun, setSelectedRun] = useState<AgentRun | null>(null);
    
    const canvasRef = useRef<HTMLCanvasElement>(null);

    const selectRun = async (sessionId: string) => {
        try {
            const run = await fetchAgentRunById(sessionId);
            setSelectedRun(run);
            
            // Map run steps to trajectory points
            const points = (run.steps || []).map((step: any, idx: number) => ({
                id: `${run.session_id}_step_${idx}`,
                x: step.x,
                y: step.y,
                timestamp: step.timestamp,
                metadata: step.metadata || {}
            }));
            
            setAllPoints(points);
            setVisiblePointsCount(points.length);
        } catch (err) {
            console.error("Failed to load run detail", err);
        }
    };

    const visiblePoints = allPoints.slice(0, visiblePointsCount);

    const activeMetric = collections.find(c => c.name === selectedCollection)?.metric;
    const isHyperbolic = looksHyperbolic(activeMetric, selectedCollection);

    // Rendering logic for Poincaré Disk
    useEffect(() => {
        const canvas = canvasRef.current;
        if (!canvas) return;
        const ctx = canvas.getContext('2d');
        if (!ctx) return;

        const render = () => {
            const w = canvas.width;
            const h = canvas.height;
            const centerX = w / 2;
            const centerY = h / 2;
            const radius = Math.min(w, h) / 2 - 20;

            ctx.clearRect(0, 0, w, h);

            // Draw Poincaré Disk Border
            ctx.beginPath();
            ctx.arc(centerX, centerY, radius, 0, Math.PI * 2);
            ctx.strokeStyle = isHyperbolic ? 'rgba(0, 243, 255, 0.25)' : 'rgba(234, 179, 8, 0.3)';
            ctx.lineWidth = 2;
            ctx.stroke();
            
            // Draw Grid Lines
            ctx.strokeStyle = 'rgba(255, 255, 255, 0.05)';
            ctx.lineWidth = 1;
            for (let r = 0.2; r < 1; r += 0.2) {
                ctx.beginPath();
                ctx.arc(centerX, centerY, radius * r, 0, Math.PI * 2);
                ctx.stroke();
            }

            // Draw Path
            if (visiblePoints.length > 1) {
                ctx.beginPath();
                ctx.moveTo(
                    centerX + visiblePoints[0].x * radius,
                    centerY + visiblePoints[0].y * radius
                );
                
                for (let i = 1; i < visiblePoints.length; i++) {
                    const p = visiblePoints[i];
                    ctx.lineTo(
                        centerX + p.x * radius,
                        centerY + p.y * radius
                    );
                }
                
                const gradient = ctx.createLinearGradient(0, 0, w, h);
                gradient.addColorStop(0, '#00f3ff');
                gradient.addColorStop(1, '#7000ff');
                ctx.strokeStyle = gradient;
                ctx.lineWidth = 3;
                ctx.lineJoin = 'round';
                ctx.stroke();
            }

            // Draw current point (Glow)
            if (visiblePoints.length > 0) {
                const last = visiblePoints[visiblePoints.length - 1];
                const px = centerX + last.x * radius;
                const py = centerY + last.y * radius;

                ctx.shadowBlur = 15;
                ctx.shadowColor = '#00f3ff';
                ctx.fillStyle = '#fff';
                ctx.beginPath();
                ctx.arc(px, py, 4, 0, Math.PI * 2);
                ctx.fill();
                ctx.shadowBlur = 0;
            }
        };

        render();
    }, [visiblePoints, isHyperbolic]);


    return (
        <div className="space-y-6 animate-in fade-in duration-700 pb-20">
            {/* Header Section with Collection Selector & Controls */}
            <div className="flex flex-col gap-3">
                <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2 text-primary">
                        <Waves className="h-5 w-5" />
                        <span className="text-sm font-semibold uppercase tracking-wider">Cognitive Engine & Geometry Analysis</span>
                    </div>

                    {/* Collection Selector */}
                    <div className="flex items-center gap-2">
                        <Database className="h-4 w-4 text-muted-foreground" />
                        <span className="text-xs text-muted-foreground font-mono">Collection:</span>
                        <select
                            value={selectedCollection}
                            onChange={(e) => setSelectedCollection(e.target.value)}
                            className="bg-zinc-900 border border-white/10 text-zinc-100 text-xs rounded px-2.5 py-1.5 font-mono focus:outline-none focus:border-cyan-500"
                        >
                            {collections.map(c => {
                                const m = (c.metric || '').toLowerCase();
                                const isH = m === 'lorentz' || m === 'poincare' || m === 'hybrid';
                                return (
                                    <option key={c.name} value={c.name}>
                                        {c.name} ({c.metric || 'default'}) {isH ? '✨ Hyperbolic' : 'Flat'}
                                    </option>
                                );
                            })}
                        </select>
                    </div>
                </div>

                <div className="flex justify-between items-center">
                    <div>
                        <h1 className="text-4xl font-bold tracking-tight text-white flex items-center gap-3">
                            Trajectory Visualizer
                            {isHyperbolic ? (
                                <Badge variant="outline" className="bg-emerald-500/10 text-emerald-400 border-emerald-500/30 text-xs gap-1 py-0.5">
                                    <Sparkles className="h-3 w-3" /> Hyperbolic Space ({activeMetric || 'Lorentz'})
                                </Badge>
                            ) : (
                                <Badge variant="outline" className="bg-amber-500/10 text-amber-400 border-amber-500/30 text-xs gap-1 py-0.5">
                                    <AlertCircle className="h-3 w-3" /> Euclidean Flat Space ({activeMetric || 'Cosine/L2'})
                                </Badge>
                            )}
                        </h1>
                        <p className="text-muted-foreground text-sm max-w-3xl mt-1">
                            Steps of agent runs recorded through <code>/api/admin/runs</code>, drawn at the coordinates the agent reported.
                        </p>
                    </div>

                    <div className="flex gap-2">
                        <Button 
                            variant="outline"
                            onClick={() => reloadRuns()}
                            className="gap-2"
                        >
                            <Clock className="h-4 w-4" />
                            Refresh
                        </Button>
                    </div>
                </div>

                {/* Geometry Warning Notice if Euclidean */}
                {!isHyperbolic && selectedCollection && (
                    <div className="bg-amber-500/10 border border-amber-500/30 rounded-lg p-3 flex items-start gap-3 text-xs text-amber-300">
                        <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-amber-400" />
                        <div>
                            <span className="font-semibold">Geometry Warning:</span> Poincaré disk projection represents negatively curved Riemannian space (&kappa; &lt; 0). Collection <code className="font-mono bg-amber-950/60 px-1 py-0.5 rounded">{selectedCollection}</code> uses Euclidean metric (&kappa; = 0). For mathematical coherence, trajectory analysis requires a collection with <strong className="underline">Lorentz</strong>, <strong className="underline">Poincaré</strong>, or <strong className="underline">Hybrid 801D</strong> metric.
                        </div>
                    </div>
                )}
            </div>

            <div className="grid grid-cols-1 xl:grid-cols-4 gap-8">
                {/* Runs Selector Sidebar */}
                <Card className="bg-black/40 border-white/5 shadow-2xl backdrop-blur-xl h-[700px] flex flex-col">
                    <CardHeader className="pb-3">
                        <CardTitle className="text-sm uppercase tracking-wider text-muted-foreground font-mono">Agent Runs</CardTitle>
                        <CardDescription>Select historical tracing session</CardDescription>
                    </CardHeader>
                    <CardContent className="flex-1 overflow-hidden p-0">
                        <ScrollArea className="h-full px-4 pb-4">
                            <div className="space-y-2">
                                {runs.length === 0 && (
                                    <p className="text-xs text-muted-foreground">
                                        No runs yet. An agent records one with <code>POST /api/admin/runs/start</code>, <code>/step</code> and <code>/end</code>.
                                    </p>
                                )}
                                {runs.map(run => (
                                    <div 
                                        key={run.session_id}
                                        onClick={() => selectRun(run.session_id)}
                                        className={`p-3 rounded-lg border cursor-pointer transition-all ${
                                            selectedRun?.session_id === run.session_id 
                                            ? 'bg-primary/10 border-primary text-white' 
                                            : 'bg-white/5 border-white/5 text-white/70 hover:bg-white/10'
                                        }`}
                                    >
                                        <div className="flex justify-between items-start mb-1">
                                            <span className="font-mono text-xs font-semibold truncate max-w-[120px]">{run.session_id}</span>
                                            <Badge 
                                                variant="outline" 
                                                className={
                                                    run.status === 'SUCCESS' 
                                                    ? 'bg-emerald-500/10 text-emerald-400 border-emerald-500/20'
                                                    : run.status === 'FAILED'
                                                    ? 'bg-rose-500/10 text-rose-400 border-rose-500/20'
                                                    : 'bg-amber-500/10 text-amber-400 border-amber-500/20'
                                                }
                                            >
                                                {run.status}
                                            </Badge>
                                        </div>
                                        <p className="text-[10px] text-muted-foreground line-clamp-2">{run.task_description}</p>
                                        <div className="flex justify-between items-center mt-2 text-[9px] font-mono text-muted-foreground">
                                            <span>{(run.total_latency_ms / 1000).toFixed(2)}s</span>
                                            <span>Steps: {run.steps?.length || 0}</span>
                                        </div>
                                    </div>
                                ))}
                            </div>
                        </ScrollArea>
                    </CardContent>
                </Card>

                {/* Poincaré Disk canvas */}
                <Card className="xl:col-span-2 bg-black/40 border-white/5 shadow-2xl relative overflow-hidden backdrop-blur-xl h-[700px] flex flex-col justify-between">
                    <div className="absolute top-0 inset-x-0 h-px bg-gradient-to-r from-transparent via-primary/50 to-transparent" />
                    <CardHeader className="flex flex-row items-center justify-between pb-2">
                        <div>
                            <CardTitle className="text-xl flex items-center gap-2">
                                <Maximize2 className="h-4 w-4 text-primary" />
                                Poincaré Projection
                            </CardTitle>
                            <CardDescription>Coordinates reported by the agent</CardDescription>
                        </div>
                        <div className="flex items-center gap-4">
                            <Badge variant="outline" className="bg-primary/5 text-primary border-primary/20">
                                {selectedRun ? selectedRun.session_id : "No run selected"}
                            </Badge>
                        </div>
                    </CardHeader>
                    <CardContent className="flex-1 flex flex-col items-center justify-center p-0">
                        <canvas 
                            ref={canvasRef} 
                            width={480} 
                            height={480} 
                            className="max-w-full h-auto drop-shadow-[0_0_50px_rgba(0,243,255,0.1)]"
                        />
                        
                        {/* Time Slider Overlay */}
                        <div className="w-full px-12 mt-4 space-y-2 pb-6">
                            <div className="flex justify-between text-[10px] uppercase tracking-widest text-muted-foreground font-mono">
                                <span>Past</span>
                                <span>Present</span>
                            </div>
                            <input 
                                type="range" 
                                min={0} 
                                max={allPoints.length} 
                                value={visiblePointsCount}
                                onChange={(e) => {
                                    setVisiblePointsCount(parseInt(e.target.value));
                                }}
                                className="w-full h-1.5 bg-white/10 rounded-lg appearance-none cursor-pointer accent-primary"
                            />
                            <div className="text-center text-[10px] text-primary/50 font-mono">
                                Step {visiblePointsCount} of {allPoints.length}
                            </div>
                        </div>
                    </CardContent>
                </Card>

                {/* Metrics and Trace Logs */}
                <div className="space-y-6 h-[700px] flex flex-col justify-between">
                    <Card className="bg-card/50 backdrop-blur-md">
                        <CardHeader className="py-3">
                            <CardTitle className="text-sm flex items-center gap-2">
                                <Activity className="h-4 w-4 text-primary" />
                                Run Analytics
                            </CardTitle>
                        </CardHeader>
                        <CardContent className="space-y-3 pb-4">
                            <div className="flex justify-between items-center p-2 rounded-lg bg-white/5 border border-white/5">
                                <span className="text-xs text-muted-foreground">Stability (Lyapunov)</span>
                                <span className={`font-mono text-xs ${
                                    selectedRun 
                                    ? selectedRun.lyapunov_stability < 0 ? 'text-emerald-400' : selectedRun.lyapunov_stability > 0 ? 'text-rose-400' : 'text-muted-foreground'
                                    : 'text-amber-400'
                                }`}>
                                    {selectedRun?.lyapunov_stability ? `${selectedRun.lyapunov_stability.toFixed(3)} (${selectedRun.lyapunov_stability < 0 ? 'STABLE' : 'CHAOTIC'})` : 'not reported'}
                                </span>
                            </div>
                            <div className="flex justify-between items-center p-2 rounded-lg bg-white/5 border border-white/5">
                                <span className="text-xs text-muted-foreground">Trust Score</span>
                                <span className="font-mono text-xs text-emerald-400">
                                    {selectedRun?.trust_score ? `${(selectedRun.trust_score * 100).toFixed(1)}%` : 'not reported'}
                                </span>
                            </div>
                            <div className="flex justify-between items-center p-2 rounded-lg bg-white/5 border border-white/5">
                                <span className="text-xs text-muted-foreground">Execution Latency</span>
                                <span className="font-mono text-xs text-primary">
                                    {selectedRun ? `${(selectedRun.total_latency_ms / 1000).toFixed(2)}s` : 'N/A'}
                                </span>
                            </div>
                        </CardContent>
                    </Card>

                    <Card className="bg-black/20 border-white/5 flex-1 flex flex-col overflow-hidden">
                        <CardHeader className="pb-2 pt-3">
                            <CardTitle className="text-xs font-mono uppercase text-muted-foreground flex items-center gap-2">
                                <Terminal className="h-3 w-3" />
                                Execution Trace Logs
                            </CardTitle>
                        </CardHeader>
                        <CardContent className="p-0 flex-1 overflow-hidden">
                            <ScrollArea className="h-full px-4 pb-4">
                                <div className="space-y-4">
                                    {visiblePoints.slice().reverse().map((p, i) => (
                                        <div key={p.id} className="relative pl-4 border-l border-white/10 py-1 animate-in slide-in-from-left-2 duration-300">
                                            <div className="absolute left-[-5px] top-2 h-2 w-2 rounded-full bg-primary" />
                                            <div className="flex justify-between text-[9px] text-muted-foreground">
                                                <span>Step {visiblePoints.length - i}</span>
                                                <span>{new Date(p.timestamp).toLocaleTimeString()}</span>
                                            </div>
                                            <p className="text-xs font-semibold text-white/90 truncate">
                                                {p.metadata?.operation || p.metadata?.action || "Step"}
                                            </p>
                                            <p className="text-[10px] text-muted-foreground font-mono leading-tight truncate">
                                                {p.metadata?.query || `Coord: (${p.x.toFixed(3)}, ${p.y.toFixed(3)})`}
                                            </p>
                                            {p.metadata?.latency_ms && (
                                                <div className="flex gap-2 text-[9px] font-mono text-primary/60 mt-0.5">
                                                    <span>{p.metadata.latency_ms}ms</span>
                                                    {p.metadata.provider && (
                                                        <>
                                                            <ArrowRight className="h-2 w-2 self-center" />
                                                            <span>{p.metadata.provider}</span>
                                                        </>
                                                    )}
                                                </div>
                                            )}
                                        </div>
                                    ))}
                                </div>
                            </ScrollArea>
                        </CardContent>
                    </Card>
                </div>
            </div>
        </div>
    )
}
