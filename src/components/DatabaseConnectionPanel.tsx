import { useState, useEffect } from "react";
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
import { useToast } from "@/hooks/use-toast";
import { Loader2, Save, TestTube, Plug, Database, Trash2 } from "lucide-react";

interface DatabaseConnectionPanelProps {
  onConnectionChange: (status: { connected: boolean; dbType?: string; database?: string }) => void;
  onNext: () => void;
}

const databaseTypes = [
  { value: "postgresql", label: "PostgreSQL", defaultPort: 5432 },
  { value: "mysql", label: "MySQL", defaultPort: 3306 },
  { value: "sqlite", label: "SQLite", defaultPort: 0 },
  { value: "sqlserver", label: "SQL Server", defaultPort: 1433 },
  { value: "oracle", label: "Oracle", defaultPort: 1521 },
  { value: "mongodb", label: "MongoDB", defaultPort: 27017 },
  { value: "access", label: "Microsoft Access", defaultPort: 0 },
];

export function DatabaseConnectionPanel({
  onConnectionChange,
  onNext,
}: DatabaseConnectionPanelProps) {
  const { toast } = useToast();
  const [isTesting, setIsTesting] = useState(false);
  const [isConnecting, setIsConnecting] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const [connectionName, setConnectionName] = useState("");
  const [saveCredentials, setSaveCredentials] = useState(false);

  const [config, setConfig] = useState({
    db_type: "postgresql",
    host: "localhost",
    port: "5432",
    database: "",
    username: "",
    password: "",
    use_ssl: false,
    connection_string: "",
  });

  const handleDbTypeChange = (value: string) => {
    const dbType = databaseTypes.find((t) => t.value === value);
    setConfig({
      ...config,
      db_type: value,
      port: dbType?.defaultPort.toString() || "",
    });
  };

  const handleTestConnection = async () => {
    setIsTesting(true);
    try {
      console.log("Testing connection...");
      const result: any = await invoke("test_database_connection", {
        config: {
          ...config,
          port: config.port ? parseInt(config.port) : null,
        },
      });
      console.log("Test result:", result);

      if (result && result.success) {
        toast({
          title: "Connection Successful",
          description: result.message + (result.server_version ? ` (${result.server_version})` : ""),
        });
      } else {
        toast({
          title: "Connection Failed",
          description: result?.message || "Unknown error occurred",
          variant: "destructive",
        });
      }
    } catch (error) {
      console.error("Test connection error:", error);
      toast({
        title: "Error",
        description: String(error),
        variant: "destructive",
      });
    } finally {
      setIsTesting(false);
    }
  };

  const handleConnect = async () => {
    setIsConnecting(true);
    try {
      console.log("Connecting...");
      const result: any = await invoke("connect_to_database", {
        config: {
          ...config,
          port: config.port ? parseInt(config.port) : null,
        },
      });
      console.log("Connect result:", result);

      if (result && result.connected) {
        const dbType = databaseTypes.find((t) => t.value === config.db_type);
        onConnectionChange({
          connected: true,
          dbType: dbType?.label,
          database: config.database,
        });
        toast({
          title: "Connected",
          description: `Successfully connected to ${dbType?.label} database`,
        });
        onNext();
      } else {
        toast({
          title: "Connection Failed",
          description: result?.message || "Could not establish connection",
          variant: "destructive",
        });
      }
    } catch (error) {
      console.error("Connect error:", error);
      toast({
        title: "Connection Error",
        description: String(error),
        variant: "destructive",
      });
    } finally {
      setIsConnecting(false);
    }
  };

  const handleSaveConnection = async () => {
    if (!connectionName) {
      toast({
        title: "Error",
        description: "Please enter a connection name",
        variant: "destructive",
      });
      return;
    }

    setIsSaving(true);
    try {
      await invoke("save_database_connection", {
        name: connectionName,
        config: {
          ...config,
          port: config.port ? parseInt(config.port) : null,
        },
        saveCredentials,
      });
      toast({
        title: "Saved",
        description: "Connection saved successfully",
      });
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

  const showHostFields = config.db_type !== "sqlite" && config.db_type !== "access";
  const showFilePath = config.db_type === "sqlite" || config.db_type === "access";

  return (
    <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 h-full overflow-auto">
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Database className="h-5 w-5" />
            Database Connection
          </CardTitle>
          <CardDescription>
            Configure your database connection settings
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="dbType">Database Type</Label>
            <Select value={config.db_type} onValueChange={handleDbTypeChange}>
              <SelectTrigger>
                <SelectValue placeholder="Select database type" />
              </SelectTrigger>
              <SelectContent>
                {databaseTypes.map((type) => (
                  <SelectItem key={type.value} value={type.value}>
                    {type.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>

          {showHostFields && (
            <>
              <div className="space-y-2">
                <Label htmlFor="host">Host</Label>
                <Input
                  id="host"
                  value={config.host}
                  onChange={(e) => setConfig({ ...config, host: e.target.value })}
                  placeholder="localhost"
                />
              </div>

              <div className="space-y-2">
                <Label htmlFor="port">Port</Label>
                <Input
                  id="port"
                  type="number"
                  value={config.port}
                  onChange={(e) => setConfig({ ...config, port: e.target.value })}
                  placeholder="5432"
                />
              </div>
            </>
          )}

          {showFilePath ? (
            <div className="space-y-2">
              <Label htmlFor="database">Database File Path</Label>
              <Input
                id="database"
                value={config.database}
                onChange={(e) => setConfig({ ...config, database: e.target.value })}
                placeholder="/path/to/database.file"
              />
            </div>
          ) : (
            <div className="space-y-2">
              <Label htmlFor="database">Database Name</Label>
              <Input
                id="database"
                value={config.database}
                onChange={(e) => setConfig({ ...config, database: e.target.value })}
                placeholder="my_database"
              />
            </div>
          )}

          {showHostFields && (
            <>
              <div className="space-y-2">
                <Label htmlFor="username">Username</Label>
                <Input
                  id="username"
                  value={config.username}
                  onChange={(e) => setConfig({ ...config, username: e.target.value })}
                  placeholder="username"
                />
              </div>

              <div className="space-y-2">
                <Label htmlFor="password">Password</Label>
                <Input
                  id="password"
                  type="password"
                  value={config.password}
                  onChange={(e) => setConfig({ ...config, password: e.target.value })}
                  placeholder="••••••••"
                />
              </div>
            </>
          )}

          <div className="flex gap-2 pt-4">
            <Button
              variant="outline"
              onClick={handleTestConnection}
              disabled={isTesting}
              className="flex-1"
            >
              {isTesting ? (
                <Loader2 className="h-4 w-4 mr-2 animate-spin" />
              ) : (
                <TestTube className="h-4 w-4 mr-2" />
              )}
              Test Connection
            </Button>
            <Button
              onClick={handleConnect}
              disabled={isConnecting}
              className="flex-1"
            >
              {isConnecting ? (
                <Loader2 className="h-4 w-4 mr-2 animate-spin" />
              ) : (
                <Plug className="h-4 w-4 mr-2" />
              )}
              Connect
            </Button>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Save className="h-5 w-5" />
            Save Connection
          </CardTitle>
          <CardDescription>
            Save this connection for future use
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="connectionName">Connection Name</Label>
            <Input
              id="connectionName"
              value={connectionName}
              onChange={(e) => setConnectionName(e.target.value)}
              placeholder="My Database Connection"
            />
          </div>

          <div className="flex items-center gap-2">
            <input
              type="checkbox"
              id="saveCredentials"
              checked={saveCredentials}
              onChange={(e) => setSaveCredentials(e.target.checked)}
              className="rounded border-gray-300"
            />
            <Label htmlFor="saveCredentials" className="text-sm cursor-pointer">
              Save credentials securely
            </Label>
          </div>

          <Button
            onClick={handleSaveConnection}
            disabled={isSaving}
            variant="secondary"
            className="w-full"
          >
            {isSaving ? (
              <Loader2 className="h-4 w-4 mr-2 animate-spin" />
            ) : (
              <Save className="h-4 w-4 mr-2" />
            )}
            Save Connection
          </Button>

          <div className="border-t pt-4 mt-4">
            <SavedConnectionsList />
          </div>
        </CardContent>
      </Card>
    </div>
  );
}

function SavedConnectionsList() {
  const { toast } = useToast();
  const [connections, setConnections] = useState<any[]>([]);
  const [isLoading, setIsLoading] = useState(false);

  console.log(isLoading)

  const loadConnections = async () => {
    setIsLoading(true);
    try {
      const result: any = await invoke("get_saved_connections");
      setConnections(result);
    } catch (error) {
      // No saved connections yet
    } finally {
      setIsLoading(false);
    }
  };

  const deleteConnection = async (name: string) => {
    try {
      await invoke("delete_connection", { name });
      toast({
        title: "Deleted",
        description: `Connection "${name}" deleted`,
      });
      loadConnections();
    } catch (error) {
      toast({
        title: "Error",
        description: String(error),
        variant: "destructive",
      });
    }
  };

  useEffect(() => {
    loadConnections();
  }, []);

  if (connections.length === 0) {
    return (
      <div>
        <h4 className="text-sm font-medium mb-2">Saved Connections</h4>
        <p className="text-sm text-muted-foreground text-center py-4">
          No saved connections
        </p>
      </div>
    );
  }

  return (
    <div>
      <h4 className="text-sm font-medium mb-2">Saved Connections</h4>
      <div className="space-y-2">
        {connections.map((conn) => (
          <div
            key={conn.name}
            className="flex items-center justify-between p-2 rounded-lg border bg-muted/50"
          >
            <div>
              <p className="font-medium text-sm">{conn.name}</p>
              <p className="text-xs text-muted-foreground">
                {conn.config.db_type} • {conn.config.database}
              </p>
            </div>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => deleteConnection(conn.name)}
            >
              <Trash2 className="h-4 w-4 text-destructive" />
            </Button>
          </div>
        ))}
      </div>
    </div>
  );
}
