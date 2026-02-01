import { useState, useEffect, useRef } from "react";

const FAVORITES_KEY = "killerport-favorites";
const WATCHED_KEY = "killerport-watched";

export function useFavorites() {
  const [favorites, setFavorites] = useState<number[]>([]);
  const [watched, setWatched] = useState<number[]>([]);
  const isInitializedRef = useRef(false);

  // Load from localStorage on mount
  useEffect(() => {
    const savedFavorites = localStorage.getItem(FAVORITES_KEY);
    const savedWatched = localStorage.getItem(WATCHED_KEY);

    if (savedFavorites) {
      try {
        setFavorites(JSON.parse(savedFavorites));
      } catch (e) {
        console.error("Failed to parse favorites:", e);
      }
    }

    if (savedWatched) {
      try {
        setWatched(JSON.parse(savedWatched));
      } catch (e) {
        console.error("Failed to parse watched:", e);
      }
    }

    // Mark as initialized after first load
    isInitializedRef.current = true;
  }, []);

  // Save favorites to localStorage (only after initialization)
  useEffect(() => {
    if (!isInitializedRef.current) return;
    localStorage.setItem(FAVORITES_KEY, JSON.stringify(favorites));
  }, [favorites]);

  // Save watched to localStorage (only after initialization)
  useEffect(() => {
    if (!isInitializedRef.current) return;
    localStorage.setItem(WATCHED_KEY, JSON.stringify(watched));
  }, [watched]);

  const toggleFavorite = (port: number) => {
    setFavorites((prev) =>
      prev.includes(port) ? prev.filter((p) => p !== port) : [...prev, port]
    );
  };

  const toggleWatched = (port: number) => {
    setWatched((prev) =>
      prev.includes(port) ? prev.filter((p) => p !== port) : [...prev, port]
    );
  };

  const isFavorite = (port: number) => favorites.includes(port);
  const isWatched = (port: number) => watched.includes(port);

  return {
    favorites,
    watched,
    toggleFavorite,
    toggleWatched,
    isFavorite,
    isWatched,
  };
}
