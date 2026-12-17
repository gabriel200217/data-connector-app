import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Card, CardContent, CardHeader, CardTitle, CardDescription } from "@/components/ui/card";
import { useToast } from "@/hooks/use-toast";
import { Loader2, Upload, FileSpreadsheet, File as FileIcon, Eye, ArrowRight } from "lucide-react";
import { cn, formatFileSize } from "@/lib/utils";

interface FileUploadPanelProps {
  onDataParsed: (data: any) => void;
  onNext: () => void;
}

interface FileInfo {
  path: string;
  name: string;
  size: number;
  type: string;
}

export function FileUploadPanel({ onDataParsed, onNext }: FileUploadPanelProps) {
  const { toast } = useToast();
  const [file, setFile] = useState<FileInfo | null>(null);
  const [isParsing, setIsParsing] = useState(false);
  const [preview, setPreview] = useState<any>(null);
  const [delimiter, setDelimiter] = useState(",");
  const [hasHeader, setHasHeader] = useState(true);

  const handleFileSelect = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "Data Files",
            extensions: ["csv", "xlsx", "xls", "txt", "tsv"],
          },
          {
            name: "CSV Files",
            extensions: ["csv", "txt", "tsv"],
          },
          {
            name: "Excel Files",
            extensions: ["xlsx", "xls"],
          },
          {
            name: "Access Database",
            extensions: ["mdb", "accdb"],
          },
        ],
      });

      if (selected && typeof selected === "string") {
        const fileName = selected.split("/").pop() || selected.split("\\").pop() || "";
        const extension = fileName.split(".").pop()?.toLowerCase() || "";
        
        // Get file info
        const info: any = await invoke("get_file_info", { filePath: selected });
        
        setFile({
          path: selected,
          name: fileName,
          size: parseInt(info.size_bytes || "0"),
          type: extension,
        });
        
        // Load preview
        loadPreview(selected, extension);
      }
    } catch (error) {
      toast({
        title: "Error",
        description: "Failed to select file: " + String(error),
        variant: "destructive",
      });
    }
  };

  const loadPreview = async (filePath: string, fileType: string) => {
    try {
      const previewData: any = await invoke("get_file_preview", {
        filePath,
        fileType: fileType === "csv" || fileType === "txt" || fileType === "tsv" ? "csv" : 
                  fileType === "xlsx" || fileType === "xls" ? "excel" : "access",
        maxRows: 10,
      });
      setPreview(previewData);
    } catch (error) {
      toast({
        title: "Preview Error",
        description: String(error),
        variant: "destructive",
      });
    }
  };

  const handleParseFile = async () => {
    if (!file) return;

    setIsParsing(true);
    try {
      let result: any;
      
      if (file.type === "csv" || file.type === "txt" || file.type === "tsv") {
        result = await invoke("parse_csv_file", {
          filePath: file.path,
          delimiter: file.type === "tsv" ? "\t" : delimiter,
          hasHeader,
        });
      } else if (file.type === "xlsx" || file.type === "xls") {
        result = await invoke("parse_excel_file", {
          filePath: file.path,
          sheetName: null,
        });
      } else if (file.type === "mdb" || file.type === "accdb") {
        result = await invoke("parse_access_file", {
          filePath: file.path,
          tableName: null,
        });
      }

      onDataParsed({
        ...result,
        filePath: file.path,
        fileName: file.name,
        fileType: file.type,
      });

      toast({
        title: "File Parsed",
        description: `Successfully parsed ${result.row_count} rows with ${result.columns.length} columns`,
      });

      onNext();
    } catch (error) {
      toast({
        title: "Parse Error",
        description: String(error),
        variant: "destructive",
      });
    } finally {
      setIsParsing(false);
    }
  };

  const getFileIcon = (type: string) => {
    if (type === "csv" || type === "txt" || type === "tsv") {
      return <FileIcon className="h-8 w-8 text-blue-500" />;
    }
    if (type === "xlsx" || type === "xls") {
      return <FileSpreadsheet className="h-8 w-8 text-green-500" />;
    }
    return <FileIcon className="h-8 w-8 text-gray-500" />;
  };

  return (
    <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 h-full overflow-auto">
      <div className="space-y-6">
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Upload className="h-5 w-5" />
              Upload File
            </CardTitle>
            <CardDescription>
              Select a CSV, Excel, or Access file to import
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <div
              onClick={handleFileSelect}
              className={cn(
                "border-2 border-dashed rounded-lg p-8 text-center cursor-pointer transition-colors",
                file
                  ? "border-primary bg-primary/5"
                  : "border-muted-foreground/25 hover:border-primary/50"
              )}
            >
              {file ? (
                <div className="flex flex-col items-center gap-2">
                  {getFileIcon(file.type)}
                  <p className="font-medium">{file.name}</p>
                  <p className="text-sm text-muted-foreground">
                    {formatFileSize(file.size)}
                  </p>
                </div>
              ) : (
                <div className="flex flex-col items-center gap-2">
                  <Upload className="h-8 w-8 text-muted-foreground" />
                  <p className="font-medium">Click to select a file</p>
                  <p className="text-sm text-muted-foreground">
                    Supports CSV, Excel, and Access files
                  </p>
                </div>
              )}
            </div>

            {file && (file.type === "csv" || file.type === "txt") && (
              <>
                <div className="space-y-2">
                  <Label htmlFor="delimiter">Delimiter</Label>
                  <Input
                    id="delimiter"
                    value={delimiter}
                    onChange={(e) => setDelimiter(e.target.value)}
                    placeholder=","
                    maxLength={1}
                  />
                </div>

                <div className="flex items-center gap-2">
                  <input
                    type="checkbox"
                    id="hasHeader"
                    checked={hasHeader}
                    onChange={(e) => setHasHeader(e.target.checked)}
                    className="rounded border-gray-300"
                  />
                  <Label htmlFor="hasHeader" className="text-sm cursor-pointer">
                    First row contains column headers
                  </Label>
                </div>
              </>
            )}

            <Button
              onClick={handleParseFile}
              disabled={!file || isParsing}
              className="w-full"
            >
              {isParsing ? (
                <Loader2 className="h-4 w-4 mr-2 animate-spin" />
              ) : (
                <ArrowRight className="h-4 w-4 mr-2" />
              )}
              Parse & Continue
            </Button>
          </CardContent>
        </Card>
      </div>

      <Card className="h-full">
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Eye className="h-5 w-5" />
            Preview
          </CardTitle>
          <CardDescription>
            Preview the first 10 rows of your data
          </CardDescription>
        </CardHeader>
        <CardContent>
          {preview ? (
            <div className="overflow-auto max-h-[500px]">
              <table className="data-table w-full">
                <thead>
                  <tr>
                    {preview.columns.map((col: string, i: number) => (
                      <th key={i} className="whitespace-nowrap">
                        {col}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {preview.rows.map((row: string[], i: number) => (
                    <tr key={i}>
                      {row.map((cell: string, j: number) => (
                        <td key={j} className="max-w-[200px] truncate">
                          {cell}
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
              {preview.total_rows > preview.preview_rows && (
                <p className="text-sm text-muted-foreground text-center mt-4">
                  Showing {preview.preview_rows} of {preview.total_rows} rows
                </p>
              )}
            </div>
          ) : (
            <div className="flex flex-col items-center justify-center h-64 text-muted-foreground">
              <Eye className="h-12 w-12 mb-4 opacity-50" />
              <p>Select a file to see preview</p>
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
