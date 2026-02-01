import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { useToast } from '../hooks/useToast';

describe('useToast', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.runOnlyPendingTimers();
    vi.useRealTimers();
  });

  it('should initialize with empty toasts array', () => {
    const { result } = renderHook(() => useToast());
    expect(result.current.toasts).toEqual([]);
  });

  it('should add a toast when showToast is called', () => {
    const { result } = renderHook(() => useToast());

    act(() => {
      result.current.showToast('success', 'Test Title', 'Test Message');
    });

    expect(result.current.toasts).toHaveLength(1);
    expect(result.current.toasts[0]).toMatchObject({
      type: 'success',
      title: 'Test Title',
      message: 'Test Message',
    });
  });

  it('should remove toast after 5 seconds', () => {
    const { result } = renderHook(() => useToast());

    act(() => {
      result.current.showToast('info', 'Title', 'Message');
    });

    expect(result.current.toasts).toHaveLength(1);

    act(() => {
      vi.advanceTimersByTime(5000);
    });

    expect(result.current.toasts).toHaveLength(0);
  });

  it('should manually remove a toast', () => {
    const { result } = renderHook(() => useToast());

    // Add a single toast
    act(() => {
      result.current.showToast('success', 'Toast', 'Message');
    });

    expect(result.current.toasts).toHaveLength(1);
    const toastId = result.current.toasts[0].id;

    // Manually remove
    act(() => {
      result.current.removeToast(toastId);
    });

    expect(result.current.toasts).toHaveLength(0);
  });

  it('should support different toast types', () => {
    const { result } = renderHook(() => useToast());

    act(() => {
      result.current.showToast('success', 'Success', 'msg');
    });
    expect(result.current.toasts[0].type).toBe('success');

    act(() => {
      result.current.showToast('error', 'Error', 'msg');
    });
    expect(result.current.toasts[1].type).toBe('error');

    act(() => {
      result.current.showToast('warning', 'Warning', 'msg');
    });
    expect(result.current.toasts[2].type).toBe('warning');

    act(() => {
      result.current.showToast('info', 'Info', 'msg');
    });
    expect(result.current.toasts[3].type).toBe('info');

    expect(result.current.toasts).toHaveLength(4);
  });
});
