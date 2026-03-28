'use client';

import { useState, useEffect } from 'react';
import { useRouter, useSearchParams } from 'next/navigation';
import { useToastContext } from '@/contexts/ToastContext';

interface GenerationTask {
  id: string;
  productId: string;
  type: string;
  status: string;
  input: any;
  output?: any;
  errorMessage?: string;
  createdAt: string;
  reviewStatus?: string;
}

interface Asset {
  id: string;
  taskId: string;
  type: string;
  url: string;
  size?: string;
  aspectRatio?: string;
  locale?: string;
  version: number;
  reviewStatus?: string;
}

interface AssetVersion {
  id: string;
  assetId: string;
  versionNumber: number;
  url: string;
  changes?: string;
  createdAt: string;
}

export default function GenerationResultPage() {
  const [task, setTask] = useState<GenerationTask | null>(null);
  const [assets, setAssets] = useState<Asset[]>([]);
  const [loading, setLoading] = useState(true);
  const [approving, setApproving] = useState(false);
  const [rejecting, setRejecting] = useState(false);
  const [showExportDialog, setShowExportDialog] = useState(false);
  const [exportFormat, setExportFormat] = useState<'json' | 'csv' | 'zip'>('json');
  const [exporting, setExporting] = useState(false);
  const [selectedAsset, setSelectedAsset] = useState<Asset | null>(null);
  const [showVersionHistory, setShowVersionHistory] = useState(false);
  const [versionHistory, setVersionHistory] = useState<AssetVersion[]>([]);
  
  const toast = useToastContext();
  const router = useRouter();
  const searchParams = useSearchParams();
  const taskId = searchParams.get('taskId');

  useEffect(() => {
    if (taskId) {
      fetchTaskDetails();
      // 轮询任务状态
      const interval = setInterval(fetchTaskDetails, 3000);
      return () => clearInterval(interval);
    }
  }, [taskId]);

  const fetchTaskDetails = async () => {
    try {
      const taskRes = await fetch(`/api/generation-tasks/${taskId}`);
      if (taskRes.ok) {
        const taskData = await taskRes.json();
        setTask(taskData);

        // 如果任务完成，获取素材
        if (taskData.status === 'success') {
          const assetsRes = await fetch(`/api/assets?taskId=${taskId}`);
          if (assetsRes.ok) {
            const assetsData = await assetsRes.json();
            setAssets(assetsData);
          }
        }
      }
    } catch (error) {
      console.error('Error fetching task details:', error);
    } finally {
      setLoading(false);
    }
  };

  const handleApprove = async () => {
    setApproving(true);
    try {
      const response = await fetch(`/api/generation-tasks/${taskId}/approve`, {
        method: 'POST',
      });

      if (response.ok) {
        toast.success('Task approved successfully!');
        fetchTaskDetails();
      } else {
        toast.error('Failed to approve task');
      }
    } catch (error) {
      console.error('Error:', error);
      toast.error('An error occurred');
    } finally {
      setApproving(false);
    }
  };

  const handleReject = async () => {
    setRejecting(true);
    try {
      const response = await fetch(`/api/generation-tasks/${taskId}/reject`, {
        method: 'POST',
      });

      if (response.ok) {
        toast.success('Task rejected');
        fetchTaskDetails();
      } else {
        toast.error('Failed to reject task');
      }
    } catch (error) {
      console.error('Error:', error);
      toast.error('An error occurred');
    } finally {
      setRejecting(false);
    }
  };

  const handleExport = async () => {
    setShowExportDialog(true);
  };

  const confirmExport = async () => {
    setExporting(true);
    try {
      const response = await fetch(`/api/assets/${assets[0]?.id}/export`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ format: exportFormat }),
      });

      if (response.ok) {
        const blob = await response.blob();
        const url = window.URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `export-${taskId}.${exportFormat}`;
        document.body.appendChild(a);
        a.click();
        window.URL.revokeObjectURL(url);
        document.body.removeChild(a);
        
        toast.success('Export completed successfully!');
        setShowExportDialog(false);
      } else {
        toast.error('Failed to export');
      }
    } catch (error) {
      console.error('Error:', error);
      toast.error('An error occurred during export');
    } finally {
      setExporting(false);
    }
  };

  const handleRegenerate = async () => {
    if (task) {
      router.push(`/generate?productId=${task.productId}&type=${task.type}`);
    }
  };

  const viewVersionHistory = async (asset: Asset) => {
    setSelectedAsset(asset);
    try {
      const response = await fetch(`/api/assets/${asset.id}/versions`);
      if (response.ok) {
        const versions = await response.json();
        setVersionHistory(versions || []);
        setShowVersionHistory(true);
        toast.success('Version history loaded');
      } else {
        toast.error('Failed to load version history');
      }
    } catch (error) {
      console.error('Error fetching version history:', error);
      toast.error('Error loading version history');
    }
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center min-h-screen">
        <div className="text-gray-500">Loading generation results...</div>
      </div>
    );
  }

  if (!task) {
    return (
      <div className="max-w-7xl mx-auto py-6 sm:px-6 lg:px-8">
        <div className="px-4 py-6 sm:px-0">
          <div className="text-center py-12">
            <p className="text-gray-500 mb-4">Task not found</p>
            <button
              onClick={() => router.push('/tasks')}
              className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700"
            >
              Back to Tasks
            </button>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="max-w-7xl mx-auto py-6 sm:px-6 lg:px-8">
      <div className="px-4 py-6 sm:px-0">
        {/* 返回按钮 */}
        <div className="mb-6">
          <button
            onClick={() => router.push('/tasks')}
            className="px-4 py-2 bg-gray-600 text-white rounded-md hover:bg-gray-700"
          >
            ← Back to Tasks
          </button>
        </div>

        {/* 任务状态 */}
        <div className="bg-white shadow overflow-hidden sm:rounded-lg mb-6">
          <div className="px-4 py-5 sm:px-6">
            <div className="flex justify-between items-center">
              <h1 className="text-2xl font-semibold text-gray-900">Generation Result</h1>
              <span className={`px-3 py-1 text-sm rounded-full ${
                task.status === 'success' ? 'bg-green-100 text-green-800' :
                task.status === 'failed' ? 'bg-red-100 text-red-800' :
                'bg-yellow-100 text-yellow-800'
              }`}>
                {task.status.toUpperCase()}
              </span>
            </div>
          </div>
          <div className="border-t border-gray-200 px-4 py-5">
            <dl className="grid grid-cols-2 gap-4">
              <div>
                <dt className="text-sm font-medium text-gray-500">Task ID</dt>
                <dd className="mt-1 text-sm text-gray-900">{task.id}</dd>
              </div>
              <div>
                <dt className="text-sm font-medium text-gray-500">Type</dt>
                <dd className="mt-1 text-sm text-gray-900">{task.type}</dd>
              </div>
              <div>
                <dt className="text-sm font-medium text-gray-500">Created At</dt>
                <dd className="mt-1 text-sm text-gray-900">{new Date(task.createdAt).toLocaleString()}</dd>
              </div>
              {task.reviewStatus && (
                <div>
                  <dt className="text-sm font-medium text-gray-500">Review Status</dt>
                  <dd className="mt-1 text-sm text-gray-900">{task.reviewStatus}</dd>
                </div>
              )}
            </dl>
          </div>
        </div>

        {/* 错误信息 */}
        {task.status === 'failed' && task.errorMessage && (
          <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
            <h3 className="text-sm font-medium text-red-800">Error Message</h3>
            <p className="mt-2 text-sm text-red-700">{task.errorMessage}</p>
          </div>
        )}

        {/* 生成的素材 */}
        {task.status === 'success' && assets.length > 0 && (
          <div className="bg-white shadow overflow-hidden sm:rounded-lg mb-6">
            <div className="px-4 py-5 sm:px-6">
              <h2 className="text-xl font-semibold text-gray-900">Generated Assets</h2>
            </div>
            <div className="border-t border-gray-200">
              <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4 p-6">
                {assets.map((asset) => (
                  <div key={asset.id} className="border rounded-lg overflow-hidden">
                    {asset.type === 'image' ? (
                      <img src={asset.url} alt="Generated asset" className="w-full h-48 object-cover" />
                    ) : asset.type === 'video' ? (
                      <video src={asset.url} controls className="w-full h-48" />
                    ) : (
                      <div className="p-4 bg-gray-50">
                        <p className="text-sm text-gray-600 whitespace-pre-wrap">{asset.url}</p>
                      </div>
                    )}
                    <div className="p-4">
                      <div className="flex justify-between items-center mb-2">
                        <span className="text-xs font-medium text-gray-500 uppercase">{asset.type}</span>
                        <span className={`text-xs px-2 py-1 rounded-full ${
                          asset.reviewStatus === 'approved' ? 'bg-green-100 text-green-800' :
                          asset.reviewStatus === 'rejected' ? 'bg-red-100 text-red-800' :
                          'bg-yellow-100 text-yellow-800'
                        }`}>
                          {asset.reviewStatus || 'pending'}
                        </span>
                      </div>
                      <div className="text-xs text-gray-500 mb-2">
                        {asset.size && <span>Size: {asset.size} | </span>}
                        {asset.aspectRatio && <span>Ratio: {asset.aspectRatio} | </span>}
                        Version: {asset.version}
                      </div>
                      <button
                        onClick={() => viewVersionHistory(asset)}
                        className="text-xs text-indigo-600 hover:text-indigo-900"
                      >
                        View Version History ({asset.version})
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}

        {/* 操作按钮 */}
        <div className="flex space-x-4">
          {task.status === 'success' && task.reviewStatus === 'pending_review' && (
            <>
              <button
                onClick={handleApprove}
                disabled={approving}
                className="px-4 py-2 bg-green-600 text-white rounded-md hover:bg-green-700 disabled:opacity-50"
              >
                Approve
              </button>
              <button
                onClick={handleReject}
                disabled={rejecting}
                className="px-4 py-2 bg-red-600 text-white rounded-md hover:bg-red-700 disabled:opacity-50"
              >
                Reject
              </button>
            </>
          )}
          {task.reviewStatus === 'approved' && (
            <button
              onClick={handleExport}
              className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700"
            >
              Export
            </button>
          )}
          <button
            onClick={handleRegenerate}
            className="px-4 py-2 bg-gray-600 text-white rounded-md hover:bg-gray-700"
          >
            Regenerate
          </button>
        </div>
      </div>

      {/* Export Dialog */}
      {showExportDialog && (
        <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
          <div className="bg-white rounded-lg p-6 max-w-md w-full mx-4">
            <h3 className="text-lg font-semibold mb-4">Export Assets</h3>
            
            <div className="mb-4">
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Select Format
              </label>
              <select
                value={exportFormat}
                onChange={(e) => setExportFormat(e.target.value as 'json' | 'csv' | 'zip')}
                className="w-full border border-gray-300 rounded-md px-3 py-2 focus:outline-none focus:ring-2 focus:ring-indigo-500"
              >
                <option value="json">JSON (All Data)</option>
                <option value="csv">CSV (Spreadsheet)</option>
                <option value="zip">ZIP (Images + Data)</option>
              </select>
            </div>

            <div className="mb-6">
              <p className="text-sm text-gray-600">
                {exportFormat === 'json' && 'Exports all asset data including metadata, URLs, and generation parameters in JSON format.'}
                {exportFormat === 'csv' && 'Exports asset information in CSV format for easy analysis in spreadsheet applications.'}
                {exportFormat === 'zip' && 'Exports a ZIP file containing all images/videos along with a metadata.json file.'}
              </p>
            </div>

            <div className="flex space-x-3">
              <button
                onClick={() => setShowExportDialog(false)}
                className="flex-1 px-4 py-2 border border-gray-300 text-gray-700 rounded-md hover:bg-gray-50"
              >
                Cancel
              </button>
              <button
                onClick={confirmExport}
                disabled={exporting}
                className="flex-1 px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 disabled:opacity-50"
              >
                {exporting ? 'Exporting...' : 'Export'}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Version History Dialog */}
      {showVersionHistory && selectedAsset && (
        <div className="fixed inset-0 bg-black bg-opacity-50 flex items-center justify-center z-50">
          <div className="bg-white rounded-lg p-6 max-w-2xl w-full mx-4 max-h-[80vh] overflow-y-auto">
            <div className="flex justify-between items-center mb-4">
              <h3 className="text-lg font-semibold">Version History</h3>
              <button
                onClick={() => setShowVersionHistory(false)}
                className="text-gray-400 hover:text-gray-600"
              >
                ✕
              </button>
            </div>

            <div className="space-y-4">
              {versionHistory.length === 0 ? (
                <p className="text-sm text-gray-500 text-center py-8">No version history available</p>
              ) : (
                versionHistory.map((version, index) => (
                  <div
                    key={version.id}
                    className={`border rounded-lg p-4 ${
                      version.versionNumber === selectedAsset.version
                        ? 'border-indigo-500 bg-indigo-50'
                        : 'border-gray-200'
                    }`}
                  >
                    <div className="flex justify-between items-start mb-2">
                      <div>
                        <h4 className="font-medium text-gray-900">
                          Version {version.versionNumber}
                        </h4>
                        <p className="text-xs text-gray-500 mt-1">
                          {new Date(version.createdAt).toLocaleString()}
                        </p>
                      </div>
                      {version.versionNumber === selectedAsset.version && (
                        <span className="text-xs px-2 py-1 bg-indigo-100 text-indigo-800 rounded-full">
                          Current
                        </span>
                      )}
                    </div>
                    
                    {version.changes && (
                      <p className="text-sm text-gray-700 mb-2">{version.changes}</p>
                    )}
                    
                    <div className="flex space-x-2">
                      <a
                        href={version.url}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="text-sm text-indigo-600 hover:text-indigo-900"
                      >
                        View Asset
                      </a>
                      {index > 0 && (
                        <button
                          className="text-sm text-red-600 hover:text-red-900"
                          onClick={() => {
                            if (confirm(`Rollback to version ${version.versionNumber}?`)) {
                              // TODO: Implement rollback
                              alert('Rollback functionality coming soon');
                            }
                          }}
                        >
                          Rollback to this version
                        </button>
                      )}
                    </div>
                  </div>
                ))
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
