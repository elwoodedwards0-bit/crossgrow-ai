'use client';

import React, { useState, useEffect, useCallback } from 'react';

interface ResourceLock {
  id: string;
  resource_type: string;
  resource_id: string;
  user_id: string;
  user_email: string | null;
  team_id: string | null;
  locked_at: string;
  expires_at: string;
  is_active: boolean;
}

interface UseResourceLockOptions {
  resourceType: string;
  resourceId: string;
  autoAcquire?: boolean;
  lockDuration?: number; // seconds, default 1800 (30 minutes)
}

export function useResourceLock({
  resourceType,
  resourceId,
  autoAcquire = false,
  lockDuration = 1800,
}: UseResourceLockOptions) {
  const [lock, setLock] = useState<ResourceLock | null>(null);
  const [isLocked, setIsLocked] = useState(false);
  const [isLockedByMe, setIsLockedByMe] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const userId = typeof window !== 'undefined' 
    ? localStorage.getItem('userId') 
    : null;

  // Check lock status
  const checkLockStatus = useCallback(async () => {
    try {
      const response = await fetch(
        `/api/teams/resources/${resourceType}/${resourceId}/lock`,
        {
          headers: {
            'Authorization': `Bearer ${localStorage.getItem('token')}`
          }
        }
      );

      if (response.ok) {
        const data = await response.json();
        if (data.locked && data.data) {
          setLock(data.data);
          setIsLocked(true);
          setIsLockedByMe(data.data.user_id === userId);
        } else {
          setLock(null);
          setIsLocked(false);
          setIsLockedByMe(false);
        }
      }
    } catch (err) {
      console.error('Failed to check lock status:', err);
    }
  }, [resourceType, resourceId, userId]);

  // Acquire lock
  const acquireLock = useCallback(async () => {
    setLoading(true);
    setError(null);

    try {
      const response = await fetch('/api/teams/resources/lock', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${localStorage.getItem('token')}`
        },
        body: JSON.stringify({
          resource_type: resourceType,
          resource_id: resourceId,
          lock_duration_secs: lockDuration
        })
      });

      if (response.ok) {
        const data = await response.json();
        setLock(data.data);
        setIsLocked(true);
        setIsLockedByMe(true);
        return true;
      } else {
        const errorData = await response.json();
        setError(errorData.message || 'Failed to acquire lock');
        return false;
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Network error');
      return false;
    } finally {
      setLoading(false);
    }
  }, [resourceType, resourceId, lockDuration]);

  // Release lock
  const releaseLock = useCallback(async () => {
    if (!lock) return;

    setLoading(true);
    setError(null);

    try {
      const response = await fetch(`/api/teams/resources/lock/${lock.id}`, {
        method: 'DELETE',
        headers: {
          'Authorization': `Bearer ${localStorage.getItem('token')}`
        }
      });

      if (response.ok) {
        setLock(null);
        setIsLocked(false);
        setIsLockedByMe(false);
        return true;
      } else {
        const errorData = await response.json();
        setError(errorData.message || 'Failed to release lock');
        return false;
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Network error');
      return false;
    } finally {
      setLoading(false);
    }
  }, [lock]);

  // Auto-refresh lock before expiration
  useEffect(() => {
    if (!isLockedByMe || !lock) return;

    const refreshInterval = setInterval(async () => {
      const now = new Date();
      const expiresAt = new Date(lock.expires_at);
      const timeUntilExpiry = expiresAt.getTime() - now.getTime();

      // Refresh when 5 minutes remaining
      if (timeUntilExpiry < 5 * 60 * 1000 && timeUntilExpiry > 0) {
        await acquireLock();
      }
    }, 60 * 1000); // Check every minute

    return () => clearInterval(refreshInterval);
  }, [isLockedByMe, lock, acquireLock]);

  // Initial check and auto-acquire
  useEffect(() => {
    checkLockStatus();

    if (autoAcquire && !isLocked) {
      acquireLock();
    }
  }, []);

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (isLockedByMe) {
        releaseLock();
      }
    };
  }, [isLockedByMe, releaseLock]);

  return {
    lock,
    isLocked,
    isLockedByMe,
    loading,
    error,
    acquireLock,
    releaseLock,
    checkLockStatus,
  };
}

// Helper component for lock indicator
export function LockIndicator({ 
  isLocked, 
  isLockedByMe, 
  userEmail 
}: { 
  isLocked: boolean; 
  isLockedByMe: boolean; 
  userEmail: string | null 
}) {
  if (!isLocked) {
    return (
      <span className="flex items-center text-green-600">
        <svg className="w-4 h-4 mr-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 11V7a4 4 0 118 0m-4 8v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2z" />
        </svg>
        可编辑
      </span>
    );
  }

  if (isLockedByMe) {
    return (
      <span className="flex items-center text-blue-600">
        <svg className="w-4 h-4 mr-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2z" />
        </svg>
        已锁定（我）
      </span>
    );
  }

  return (
    <span className="flex items-center text-red-600">
      <svg className="w-4 h-4 mr-1" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2z" />
      </svg>
      被 {userEmail} 锁定
    </span>
  );
}
