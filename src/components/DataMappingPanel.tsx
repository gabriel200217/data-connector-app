import { useState, useEffect, useRef, useMemo } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Card, CardContent } from "@/components/ui/card";
import { useToast } from "@/hooks/use-toast";
import { Loader2, ArrowLeftRight, Database, ArrowRight, X, Table as TableIcon } from "lucide-react";

interface DataMappingPanelProps {
  parsedData: any;
  connectionStatus: {
    connected: boolean;
    dbType?: string;
    database?: string;
  };
  onMappingComplete: (mapping: any) => void;
  onNext: () => void;
}

interface ColumnInfo {
  name: string;
  data_type: string;
  nullable: boolean;
  max_length?: number;
  is_primary_key: boolean;
}

interface MappingStep {
  id: string;
  tableName: string;
  mappings: Record<string, string>;
  tableColumns: ColumnInfo[];
}

export function DataMappingPanel({
  parsedData,
  connectionStatus,
  onMappingComplete,
  onNext,
}: DataMappingPanelProps) {
  const { toast } = useToast();
  const [tables, setTables] = useState<string[]>([]);
  const [steps, setSteps] = useState<MappingStep[]>([
    { id: "step_1", tableName: "", mappings: {}, tableColumns: [] }
  ]);
  const [activeStepIndex, setActiveStepIndex] = useState(0);
  const [_isLoading, setIsLoading] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  
  const [activeSource, setActiveSource] = useState<{ stepIndex: number, field: string } | null>(null);
  
  const containerRef = useRef<HTMLDivElement>(null);
  const sourceRefs = useRef<Record<string, HTMLDivElement | null>>({});
  const targetRefs = useRef<Record<string, HTMLDivElement | null>>({});
  const [coords, _setCoords] = useState<{ 
    source: Record<string, { x: number, y: number }>, 
    target: Record<string, { x: number, y: number }> 
  }>({ source: {}, target: {} });

  useEffect(() => {
    if (connectionStatus.connected) {
      loadTables();
    }
  }, [connectionStatus.connected]);

  const loadTables = async () => {
    setIsLoading(true);
    try {
      const result: string[] = await invoke("get_database_tables");
      setTables(result);
    } catch (error) {
      toast({
        title: "Error",
        description: "Failed to load tables: " + String(error),
        variant: "destructive",
      });
    } finally {
      setIsLoading(false);
    }
  };

  const loadTableColumns = async (tableName: string, stepIndex: number) => {
    if (!tableName) return;
    setIsLoading(true);
    try {
      const result: ColumnInfo[] = await invoke("get_table_columns", { tableName });
      
      setSteps(prev => prev.map((s, i) => {
        if (i === stepIndex) {
          // Auto-map fields with matching names for the first step
          const autoMappings: Record<string, string> = { ...s.mappings };
          if (stepIndex === 0 && parsedData?.columns) {
            parsedData.columns.forEach((sourceCol: string) => {
              const matchingTarget = result.find(
                (targetCol) => targetCol.name.toLowerCase() === sourceCol.toLowerCase()
              );
              if (matchingTarget && !autoMappings[sourceCol]) {
                autoMappings[sourceCol] = matchingTarget.name;
              }
            });
          }
          return { ...s, tableName, tableColumns: result, mappings: autoMappings };
        }
        return s;
      }));
    } catch (error) {
      toast({
        title: "Error",
        description: "Failed to load columns: " + String(error),
        variant: "destructive",
      });
    } finally {
      setIsLoading(false);
    }
  };

  const addStep = () => {
    const nextId = `step_${steps.length + 1}`;
    setSteps([...steps, { id: nextId, tableName: "", mappings: {}, tableColumns: [] }]);
    setActiveStepIndex(steps.length);
  };

  const removeStep = (index: number) => {
    if (steps.length === 1) return;
    const newSteps = steps.filter((_, i) => i !== index);
    setSteps(newSteps);
    setActiveStepIndex(Math.max(0, activeStepIndex - 1));
  };

  const handleTableChange = (tableName: string, stepIndex: number) => {
    loadTableColumns(tableName, stepIndex);
  };

  const handleSourceClick = (field: string) => {
    if (activeSource && activeSource.field === field) {
      setActiveSource(null);
    } else {
      setActiveSource({ stepIndex: activeStepIndex, field });
    }
  };

  const handleTargetClick = (targetField: string, stepIndex: number) => {
    if (activeSource) {
      setSteps(prev => prev.map((s, i) => {
        if (i === stepIndex) {
          return {
            ...s,
            mappings: { ...s.mappings, [activeSource.field]: targetField }
          };
        }
        return s;
      }));
      setActiveSource(null);
    }
  };

  const removeMapping = (sourceField: string, stepIndex: number) => {
    setSteps(prev => prev.map((s, i) => {
      if (i === stepIndex) {
        const newMappings = { ...s.mappings };
        delete newMappings[sourceField];
        return { ...s, mappings: newMappings };
      }
      return s;
    }));
  };

  const handleSaveMapping = async () => {
    const validSteps = steps.filter(s => s.tableName && Object.keys(s.mappings).length > 0);
    if (validSteps.length === 0) {
      toast({
        title: "Error",
        description: "Please configure at least one table mapping",
        variant: "destructive",
      });
      return;
    }

    setIsSaving(true);
    try {
      // Create a workflow object
      const workflow = {
        id: `workflow_${Date.now()}`,
        name: `Import to ${validSteps.map(s => s.tableName).join(", ")}`,
        steps: validSteps.map(s => ({
          id: s.id,
          step_type: "create",
          table_name: s.tableName,
          field_mappings: s.mappings,
          depends_on: steps.slice(0, steps.indexOf(s)).map(prev => prev.id)
        })),
        source_data: parsedData,
        created_at: new Date().toISOString(),
        updated_at: new Date().toISOString()
      };

      // We'll pass this workflow to the next panel
      onMappingComplete({ type: "workflow", workflow });
      onNext();
    } catch (error) {
      toast({
        title: "Error",
        description: String(error),
        variant: "destructive",
      });
    } finally {
      setIsSaving(false);
    }
  };

  const activeStep = steps[activeStepIndex];

  // Source options for the current step
  const sourceOptions = [
    ...(parsedData?.columns || []).map((col: string) => ({ id: col, label: col, type: "file" })),
    // Previous steps references
    ...steps.slice(0, activeStepIndex).map(prev => ({
      id: `$${prev.id}.last_id`,
      label: `ID from ${prev.tableName}`,
      type: "reference"
    }))
  ];

  const renderedArrows = useMemo(() => {
    return Object.entries(activeStep?.mappings || {}).map(([source, target]) => {
      const start = coords.source[source];
      const end = coords.target[target];
      if (!start || !end) return null;

      const midX = (start.x + end.x) / 2;
      const path = `M ${start.x} ${start.y} C ${midX} ${start.y}, ${midX} ${end.y}, ${end.x} ${end.y}`;

      return (
        <g key={`${source}-${target}`}>
          <path
            d={path}
            fill="none"
            stroke="hsl(var(--primary))"
            strokeWidth="2"
            markerEnd="url(#arrowhead)"
            className="transition-all duration-300"
          />
          <circle cx={start.x} cy={start.y} r="3" fill="hsl(var(--primary))" />
        </g>
      );
    });
  }, [activeStep?.mappings, coords]);

  if (!parsedData) {
    return (
      <Card className="h-full flex items-center justify-center">
        <div className="text-center text-muted-foreground">
          <ArrowLeftRight className="h-12 w-12 mx-auto mb-4 opacity-50" />
          <p>Please upload a file first</p>
        </div>
      </Card>
    );
  }

  if (!connectionStatus.connected) {
    return (
      <Card className="h-full flex items-center justify-center">
        <div className="text-center text-muted-foreground">
          <Database className="h-12 w-12 mx-auto mb-4 opacity-50" />
          <p>Please connect to a database first</p>
        </div>
      </Card>
    );
  }

  return (
    <div className="flex flex-col gap-6 h-full overflow-hidden">
      <div className="flex items-center justify-between bg-muted/30 p-4 rounded-xl border border-muted-foreground/10">
        <div className="flex items-center gap-4">
          <div className="flex -space-x-2">
            {steps.map((step, idx) => (
              <Button
                key={step.id}
                variant={activeStepIndex === idx ? "default" : "outline"}
                className={`rounded-full h-10 w-10 p-0 border-2 ${activeStepIndex === idx ? "z-10 shadow-md" : "hover:z-10"}`}
                onClick={() => setActiveStepIndex(idx)}
              >
                {idx + 1}
              </Button>
            ))}
          </div>
          <Button variant="ghost" size="sm" onClick={addStep} className="rounded-full border border-dashed">
            + Add Table
          </Button>
          
          <div className="h-8 w-[1px] bg-muted-foreground/20 mx-2" />
          
          <div className="w-64">
            <Select 
              value={activeStep?.tableName} 
              onValueChange={(val) => handleTableChange(val, activeStepIndex)}
            >
              <SelectTrigger>
                <SelectValue placeholder="Select target table" />
              </SelectTrigger>
              <SelectContent>
                {tables.map((table) => (
                  <SelectItem key={table} value={table}>
                    {table}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
          
          {steps.length > 1 && (
            <Button 
              variant="ghost" 
              size="icon" 
              onClick={() => removeStep(activeStepIndex)}
              className="text-destructive hover:text-destructive hover:bg-destructive/10"
            >
              <X className="h-4 w-4" />
            </Button>
          )}
        </div>

        <Button
          onClick={handleSaveMapping}
          disabled={isSaving || steps.every(s => !s.tableName || Object.keys(s.mappings).length === 0)}
        >
          {isSaving ? (
            <Loader2 className="h-4 w-4 mr-2 animate-spin" />
          ) : (
            <ArrowRight className="h-4 w-4 mr-2" />
          )}
          Continue to Transfer
        </Button>
      </div>

      <Card className="flex-1 overflow-hidden relative" ref={containerRef}>
        <CardContent className="h-full p-6 overflow-auto">
          {activeStep?.tableName ? (
            <div className="min-h-full flex justify-between gap-20 relative py-10 px-4">
              {/* SVG Layer for arrows */}
              <svg className="absolute inset-0 pointer-events-none w-full h-full" style={{ minHeight: "100%" }}>
                <defs>
                  <marker id="arrowhead" markerWidth="10" markerHeight="7" refX="9" refY="3.5" orient="auto">
                    <polygon points="0 0, 10 3.5, 0 7" fill="hsl(var(--primary))" />
                  </marker>
                </defs>
                {renderedArrows}
                {activeSource && coords.source[activeSource.field] && (
                   <line 
                     x1={coords.source[activeSource.field].x} 
                     y1={coords.source[activeSource.field].y} 
                     x2={coords.source[activeSource.field].x + 20} 
                     y2={coords.source[activeSource.field].y}
                     stroke="hsl(var(--primary))" strokeWidth="2" strokeDasharray="4 4" className="animate-pulse"
                   />
                )}
              </svg>

              {/* Source Column */}
              <div className="flex flex-col gap-4 z-10 w-1/3">
                <div className="text-xs font-bold text-muted-foreground mb-2 uppercase tracking-widest border-b pb-2">
                  Sources Available
                </div>
                <div className="flex flex-col gap-2">
                  {sourceOptions.map((opt) => (
                    <div
                      key={opt.id}
                      ref={(el) => (sourceRefs.current[opt.id] = el)}
                      className={`
                        group flex items-center justify-between p-3 rounded-lg border transition-all cursor-pointer
                        ${activeStep.mappings[opt.id] 
                          ? "border-primary bg-primary/5 shadow-sm" 
                          : activeSource?.field === opt.id 
                            ? "border-primary ring-2 ring-primary/20 bg-muted" 
                            : "border-muted-foreground/20 hover:border-muted-foreground/40 bg-card"}
                      `}
                      onClick={() => handleSourceClick(opt.id)}
                    >
                      <div className="flex flex-col">
                        <span className="text-sm font-medium">{opt.label}</span>
                        <span className="text-[9px] opacity-60 font-mono">
                          {opt.type === "file" ? "FILE COLUMN" : "PREVIOUS STEP REF"}
                        </span>
                      </div>
                      {activeStep.mappings[opt.id] && (
                        <Button
                          variant="ghost" size="icon" className="h-5 w-5 opacity-0 group-hover:opacity-100"
                          onClick={(e) => { e.stopPropagation(); removeMapping(opt.id, activeStepIndex); }}
                        >
                          <X className="h-3 w-3" />
                        </Button>
                      )}
                    </div>
                  ))}
                </div>
              </div>

              {/* Target Column */}
              <div className="flex flex-col gap-4 z-10 w-1/3">
                <div className="flex flex-col items-center mb-2">
                  <div className="border border-primary/20 rounded-lg p-2 w-full text-center font-bold text-sm bg-primary/5 flex items-center justify-center gap-2">
                    <TableIcon className="h-4 w-4" />
                    {activeStep.tableName}
                  </div>
                </div>
                
                <div className="flex flex-col gap-2">
                  {activeStep.tableColumns.map((col) => (
                    <div
                      key={col.name}
                      ref={(el) => (targetRefs.current[col.name] = el)}
                      className={`
                        p-3 rounded-lg border transition-all cursor-pointer
                        ${Object.values(activeStep.mappings).includes(col.name)
                          ? "border-primary bg-primary/5"
                          : "border-muted-foreground/20 hover:border-muted-foreground/40 bg-card"}
                      `}
                      onClick={() => handleTargetClick(col.name, activeStepIndex)}
                    >
                      <div className="flex flex-col">
                        <span className="text-sm font-medium">{col.name}</span>
                        <span className="text-[9px] opacity-60 font-mono">
                          {col.data_type} {!col.nullable && "*"} {col.is_primary_key && "(PK)"}
                        </span>
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          ) : (
            <div className="flex flex-col items-center justify-center h-full text-muted-foreground py-20">
              <TableIcon className="h-16 w-16 mb-4 opacity-10" />
              <h3 className="text-lg font-medium">Step {activeStepIndex + 1}: Select a Table</h3>
              <p className="max-w-xs text-center mt-2">
                Choose a database table to map your data to for this step of the workflow.
              </p>
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
