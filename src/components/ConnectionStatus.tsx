import { Database, CheckCircle2, XCircle } from "lucide-react";
import { cn } from "@/lib/utils";

interface ConnectionStatusProps {
  status: {
    connected: boolean;
    dbType?: string;
    database?: string;
  };
}

export function ConnectionStatus({ status }: ConnectionStatusProps) {
  return (
    <div
      className={cn(
        "flex items-center gap-3 px-4 py-2 rounded-lg border",
        status.connected
          ? "bg-green-50 border-green-200 dark:bg-green-950 dark:border-green-800"
          : "bg-gray-50 border-gray-200 dark:bg-gray-900 dark:border-gray-800"
      )}
    >
      <div
        className={cn(
          "p-1.5 rounded-full",
          status.connected ? "bg-green-100 dark:bg-green-900" : "bg-gray-200 dark:bg-gray-800"
        )}
      >
        <Database
          className={cn(
            "h-4 w-4",
            status.connected
              ? "text-green-600 dark:text-green-400"
              : "text-gray-500 dark:text-gray-400"
          )}
        />
      </div>
      <div className="flex flex-col">
        <span className="text-sm font-medium">
          {status.connected ? "Connected" : "Not Connected"}
        </span>
        {status.connected && status.dbType && (
          <span className="text-xs text-muted-foreground">
            {status.dbType} • {status.database}
          </span>
        )}
      </div>
      {status.connected ? (
        <CheckCircle2 className="h-5 w-5 text-green-500 ml-2" />
      ) : (
        <XCircle className="h-5 w-5 text-gray-400 ml-2" />
      )}
    </div>
  );
}
