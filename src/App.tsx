import { useState } from "react";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { DatabaseConnectionPanel } from "@/components/DatabaseConnectionPanel";
import { FileUploadPanel } from "@/components/FileUploadPanel";
import { DataMappingPanel } from "@/components/DataMappingPanel";
import { DataTransferPanel } from "@/components/DataTransferPanel";
import { ConnectionStatus } from "@/components/ConnectionStatus";
import { Toaster } from "@/components/ui/toaster";
import { Database, FileSpreadsheet, ArrowLeftRight, Play } from "lucide-react";

function App() {
  const [activeTab, setActiveTab] = useState("connection");
  const [connectionStatus, setConnectionStatus] = useState<{
    connected: boolean;
    dbType?: string;
    database?: string;
  }>({ connected: false });
  const [parsedData, setParsedData] = useState<any>(null);
  const [fieldMapping, setFieldMapping] = useState<any>(null);

  return (
    <div className="min-h-screen bg-background flex flex-col">
      {/* Header */}
      <header className="border-b bg-card px-6 py-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className="p-2 bg-primary rounded-lg">
              <Database className="h-6 w-6 text-primary-foreground" />
            </div>
            <div>
              <h1 className="text-xl font-semibold">Data Connector</h1>
              <p className="text-sm text-muted-foreground">
                Connect documents to databases seamlessly
              </p>
            </div>
          </div>
          <ConnectionStatus status={connectionStatus} />
        </div>
      </header>

      {/* Main Content */}
      <main className="flex-1 p-6">
        <Tabs value={activeTab} onValueChange={setActiveTab} className="h-full">
          <TabsList className="grid w-full grid-cols-4 max-w-2xl">
            <TabsTrigger value="connection" className="gap-2">
              <Database className="h-4 w-4" />
              Connection
            </TabsTrigger>
            <TabsTrigger value="file" className="gap-2">
              <FileSpreadsheet className="h-4 w-4" />
              File Upload
            </TabsTrigger>
            <TabsTrigger value="mapping" className="gap-2">
              <ArrowLeftRight className="h-4 w-4" />
              Mapping
            </TabsTrigger>
            <TabsTrigger value="transfer" className="gap-2">
              <Play className="h-4 w-4" />
              Transfer
            </TabsTrigger>
          </TabsList>

          <div className="mt-6 h-[calc(100vh-220px)]">
            <TabsContent value="connection" className="h-full mt-0">
              <DatabaseConnectionPanel
                onConnectionChange={setConnectionStatus}
                onNext={() => setActiveTab("file")}
              />
            </TabsContent>

            <TabsContent value="file" className="h-full mt-0">
              <FileUploadPanel
                onDataParsed={setParsedData}
                onNext={() => setActiveTab("mapping")}
              />
            </TabsContent>

            <TabsContent value="mapping" className="h-full mt-0">
              <DataMappingPanel
                parsedData={parsedData}
                connectionStatus={connectionStatus}
                onMappingComplete={setFieldMapping}
                onNext={() => setActiveTab("transfer")}
              />
            </TabsContent>

            <TabsContent value="transfer" className="h-full mt-0">
              <DataTransferPanel
                parsedData={parsedData}
                fieldMapping={fieldMapping}
                connectionStatus={connectionStatus}
              />
            </TabsContent>
          </div>
        </Tabs>
      </main>

      <Toaster />
    </div>
  );
}

export default App;
