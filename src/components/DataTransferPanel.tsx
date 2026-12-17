import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Card, CardContent, CardHeader, CardTitle, CardDescription } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { useToast } from "@/hooks/use-toast";
import { Loader2, Play, Upload, CheckCircle2, AlertCircle, RotateCcw } from "lucide-react";

interface DataTransferPanelProps {
  parsedData: any;
  fieldMapping: any;
  connectionStatus: {
    connected: boolean;
    dbType?: string;
    database?: string;
  };
}

interface ImportResult {
  success: boolean;
  rows_imported: number;
  rows_skipped: number;
  rows_failed: number;
  errors: string[];
  execution_time_ms: number;
}

export function DataTransferPanel({
  parsedData,
  fieldMapping,
  //connectionStatus,
}: DataTransferPanelProps) {
  const { toast } = useToast();
  const [isImporting, setIsImporting] = useState(false);
  const [importResult, setImportResult] = useState<ImportResult | null>(null);
  const [batchSize, setBatchSize] = useState("1000");
  const [onDuplicate, setOnDuplicate] = useState("skip");
  const [skipHeader, setSkipHeader] = useState(true);
  const [continueOnError, setContinueOnError] = useState(true);
  const [progress, setProgress] = useState(0);

  const handleImport = async () => {
    if (!parsedData || !fieldMapping) {
      toast({
        title: "Error",
        description: "Please complete file upload and field mapping first",
        variant: "destructive",
      });
      return;
    }

    setIsImporting(true);
    setProgress(0);
    setImportResult(null);

    try {
      const options = {
        batch_size: parseInt(batchSize),
        continue_on_error: continueOnError,
        transaction_mode: "workflow",
        dry_run: false
      };

      // Simulate progress updates
      const progressInterval = setInterval(() => {
        setProgress((prev) => Math.min(prev + 10, 90));
      }, 500);

      let result: any;
      if (fieldMapping.type === "workflow") {
        result = await invoke("execute_workflow", {
          workflow: fieldMapping.workflow,
          options,
        });
        
        // Transform workflow result to ImportResult-like for the UI
        const totalImported = result.step_results.reduce((acc: number, step: any) => acc + step.records_inserted, 0);
        const totalFailed = result.step_results.reduce((acc: number, step: any) => acc + step.errors.length, 0);
        
        setImportResult({
          success: totalFailed === 0 || continueOnError,
          rows_imported: totalImported,
          rows_skipped: 0,
          rows_failed: totalFailed,
          errors: result.step_results.flatMap((s: any) => s.errors),
          execution_time_ms: 0, // Calculated later if needed
        });
      } else {
        result = await invoke("import_data_to_table", {
          data: parsedData,
          tableName: fieldMapping.tableName,
          mapping: fieldMapping,
          options: {
            ...options,
            skip_header: skipHeader,
            on_duplicate: onDuplicate,
            validate_data: true,
          },
        });
        setImportResult(result);
      }

      clearInterval(progressInterval);
      setProgress(100);

      if (result.success) {
        toast({
          title: "Import Complete",
          description: `Successfully imported ${result.rows_imported} rows in ${result.execution_time_ms}ms`,
        });
      } else {
        toast({
          title: "Import Completed with Errors",
          description: `${result.rows_failed} rows failed to import`,
          variant: "destructive",
        });
      }
    } catch (error) {
      toast({
        title: "Import Error",
        description: String(error),
        variant: "destructive",
      });
    } finally {
      setIsImporting(false);
    }
  };

  const handleReset = () => {
    setImportResult(null);
    setProgress(0);
  };

  if (!parsedData || !fieldMapping) {
    return (
      <Card className="h-full flex items-center justify-center">
        <div className="text-center text-muted-foreground">
          <Upload className="h-12 w-12 mx-auto mb-4 opacity-50" />
          <p>Please complete file upload and field mapping first</p>
        </div>
      </Card>
    );
  }

  return (
    <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 h-full overflow-auto">
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Play className="h-5 w-5" />
            Import Settings
          </CardTitle>
          <CardDescription>
            Configure import options before starting the data transfer
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="batchSize">Batch Size</Label>
            <Input
              id="batchSize"
              type="number"
              value={batchSize}
              onChange={(e) => setBatchSize(e.target.value)}
              min="1"
              max="10000"
            />
            <p className="text-xs text-muted-foreground">
              Number of rows to insert in each batch
            </p>
          </div>

          <div className="space-y-2">
            <Label htmlFor="onDuplicate">On Duplicate</Label>
            <Select value={onDuplicate} onValueChange={setOnDuplicate}>
              <SelectTrigger>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="skip">Skip duplicates</SelectItem>
                <SelectItem value="update">Update existing</SelectItem>
                <SelectItem value="replace">Replace all</SelectItem>
                <SelectItem value="abort">Abort on duplicate</SelectItem>
              </SelectContent>
            </Select>
          </div>

          <div className="flex items-center gap-2">
            <input
              type="checkbox"
              id="skipHeader"
              checked={skipHeader}
              onChange={(e) => setSkipHeader(e.target.checked)}
              className="rounded border-gray-300"
            />
            <Label htmlFor="skipHeader" className="text-sm cursor-pointer">
              Skip header row
            </Label>
          </div>

          <div className="flex items-center gap-2">
            <input
              type="checkbox"
              id="continueOnError"
              checked={continueOnError}
              onChange={(e) => setContinueOnError(e.target.checked)}
              className="rounded border-gray-300"
            />
            <Label htmlFor="continueOnError" className="text-sm cursor-pointer">
              Continue on error
            </Label>
          </div>

          <div className="pt-4 border-t">
            <div className="flex items-center justify-between text-sm mb-2">
              <span>Source:</span>
              <span className="font-medium">{parsedData?.fileName}</span>
            </div>
            <div className="flex items-center justify-between text-sm mb-2">
              <span>Rows:</span>
              <span className="font-medium">{parsedData?.row_count?.toLocaleString()}</span>
            </div>
            <div className="flex items-center justify-between text-sm mb-2">
              <span>Columns:</span>
              <span className="font-medium">{parsedData?.columns?.length}</span>
            </div>
            <div className="flex items-center justify-between text-sm">
              <span>Mapped Fields:</span>
              <span className="font-medium">
                {Object.keys(fieldMapping?.mappings || {}).filter(
                  (k) => fieldMapping.mappings[k]
                ).length}
              </span>
            </div>
          </div>

          <Button
            onClick={handleImport}
            disabled={isImporting}
            className="w-full"
          >
            {isImporting ? (
              <Loader2 className="h-4 w-4 mr-2 animate-spin" />
            ) : (
              <Upload className="h-4 w-4 mr-2" />
            )}
            {isImporting ? "Importing..." : "Start Import"}
          </Button>

          {isImporting && (
            <div className="space-y-2">
              <Progress value={progress} />
              <p className="text-xs text-center text-muted-foreground">
                {progress}% complete
              </p>
            </div>
          )}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <CheckCircle2 className="h-5 w-5" />
            Import Results
          </CardTitle>
          <CardDescription>
            View the results of your data import
          </CardDescription>
        </CardHeader>
        <CardContent>
          {importResult ? (
            <div className="space-y-4">
              <div
                className={`p-4 rounded-lg ${
                  importResult.success
                    ? "bg-green-50 border border-green-200 dark:bg-green-950 dark:border-green-800"
                    : "bg-yellow-50 border border-yellow-200 dark:bg-yellow-950 dark:border-yellow-800"
                }`}
              >
                <div className="flex items-center gap-2 mb-2">
                  {importResult.success ? (
                    <CheckCircle2 className="h-5 w-5 text-green-600 dark:text-green-400" />
                  ) : (
                    <AlertCircle className="h-5 w-5 text-yellow-600 dark:text-yellow-400" />
                  )}
                  <span className="font-medium">
                    {importResult.success ? "Import Successful" : "Import Completed with Warnings"}
                  </span>
                </div>
                <p className="text-sm text-muted-foreground">
                  Execution time: {importResult.execution_time_ms}ms
                </p>
              </div>

              <div className="grid grid-cols-3 gap-4">
                <div className="p-4 rounded-lg bg-green-50 dark:bg-green-950 text-center">
                  <p className="text-2xl font-bold text-green-600 dark:text-green-400">
                    {importResult.rows_imported.toLocaleString()}
                  </p>
                  <p className="text-xs text-muted-foreground">Imported</p>
                </div>
                <div className="p-4 rounded-lg bg-yellow-50 dark:bg-yellow-950 text-center">
                  <p className="text-2xl font-bold text-yellow-600 dark:text-yellow-400">
                    {importResult.rows_skipped.toLocaleString()}
                  </p>
                  <p className="text-xs text-muted-foreground">Skipped</p>
                </div>
                <div className="p-4 rounded-lg bg-red-50 dark:bg-red-950 text-center">
                  <p className="text-2xl font-bold text-red-600 dark:text-red-400">
                    {importResult.rows_failed.toLocaleString()}
                  </p>
                  <p className="text-xs text-muted-foreground">Failed</p>
                </div>
              </div>

              {importResult.errors.length > 0 && (
                <div className="border rounded-lg p-4">
                  <h4 className="text-sm font-medium mb-2 flex items-center gap-2">
                    <AlertCircle className="h-4 w-4 text-red-500" />
                    Errors ({importResult.errors.length})
                  </h4>
                  <div className="max-h-40 overflow-auto space-y-1">
                    {importResult.errors.map((error, i) => (
                      <p key={i} className="text-xs text-red-600 dark:text-red-400">
                        {error}
                      </p>
                    ))}
                  </div>
                </div>
              )}

              <Button onClick={handleReset} variant="outline" className="w-full">
                <RotateCcw className="h-4 w-4 mr-2" />
                Import Another File
              </Button>
            </div>
          ) : (
            <div className="flex flex-col items-center justify-center h-64 text-muted-foreground">
              <Play className="h-12 w-12 mb-4 opacity-50" />
              <p>Configure settings and click Start Import</p>
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
