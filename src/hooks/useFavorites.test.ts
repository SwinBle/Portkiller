import { describe, it, expect, vi, beforeEach } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { useFavorites } from '../hooks/useFavorites';

describe('useFavorites', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.getItem = vi.fn(() => null);
    localStorage.setItem = vi.fn();
  });

  it('should initialize with empty arrays', () => {
    const { result } = renderHook(() => useFavorites());
    expect(result.current.favorites).toEqual([]);
    expect(result.current.watched).toEqual([]);
  });

  it('should toggle favorite', () => {
    const { result } = renderHook(() => useFavorites());

    // Add favorite
    act(() => {
      result.current.toggleFavorite(3000);
    });
    expect(result.current.favorites).toContain(3000);
    expect(result.current.isFavorite(3000)).toBe(true);

    // Remove favorite
    act(() => {
      result.current.toggleFavorite(3000);
    });
    expect(result.current.favorites).not.toContain(3000);
    expect(result.current.isFavorite(3000)).toBe(false);
  });

  it('should toggle watched', () => {
    const { result } = renderHook(() => useFavorites());

    // Add to watched
    act(() => {
      result.current.toggleWatched(8080);
    });
    expect(result.current.watched).toContain(8080);
    expect(result.current.isWatched(8080)).toBe(true);

    // Remove from watched
    act(() => {
      result.current.toggleWatched(8080);
    });
    expect(result.current.watched).not.toContain(8080);
    expect(result.current.isWatched(8080)).toBe(false);
  });

  it('should handle multiple favorites', () => {
    const { result } = renderHook(() => useFavorites());

    act(() => {
      result.current.toggleFavorite(3000);
      result.current.toggleFavorite(8080);
      result.current.toggleFavorite(5432);
    });

    expect(result.current.favorites).toHaveLength(3);
    expect(result.current.favorites).toContain(3000);
    expect(result.current.favorites).toContain(8080);
    expect(result.current.favorites).toContain(5432);
  });

  it('should load from localStorage', () => {
    localStorage.getItem = vi.fn((key) => {
      if (key === 'killerport-favorites') return JSON.stringify([3000, 8080]);
      if (key === 'killerport-watched') return JSON.stringify([22]);
      return null;
    });

    const { result } = renderHook(() => useFavorites());

    expect(result.current.favorites).toEqual([3000, 8080]);
    expect(result.current.watched).toEqual([22]);
  });
});
