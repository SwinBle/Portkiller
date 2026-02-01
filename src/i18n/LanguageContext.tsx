import React, { createContext, useContext, useState, useEffect } from "react";
import { Translations, TranslationKey } from "./types";
import { en } from "./en";
import { th } from "./th";

type Language = "en" | "th";

interface LanguageContextType {
  language: Language;
  setLanguage: (lang: Language) => void;
  t: (key: TranslationKey) => string;
}

const LanguageContext = createContext<LanguageContextType | undefined>(undefined);

export function LanguageProvider({ children }: { children: React.ReactNode }) {
  const [language, setLanguage] = useState<Language>(() => {
    const saved = localStorage.getItem("killerport_language");
    return (saved as Language) || "en";
  });

  useEffect(() => {
    localStorage.setItem("killerport_language", language);
  }, [language]);

  const t = (key: TranslationKey): string => {
    const translations = language === "th" ? th : en;
    return translations[key] || key;
  };

  return (
    <LanguageContext.Provider value={{ language, setLanguage, t }}>
      {children}
    </LanguageContext.Provider>
  );
}

export function useTranslation() {
  const context = useContext(LanguageContext);
  if (!context) {
    throw new Error("useTranslation must be used within a LanguageProvider");
  }
  return context;
}
