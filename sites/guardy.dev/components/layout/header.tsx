"use client";

import { Shield, GitBranch, Moon, Sun } from "lucide-react";
import Link from "next/link";
import { Button } from "@/components/ui/button";
import { useState, useEffect } from "react";
import { usePathname } from "next/navigation";

export function Header() {
  const [theme, setTheme] = useState<"dark" | "light">("dark");
  const pathname = usePathname();

  useEffect(() => {
    const savedTheme = localStorage.getItem("theme") as "dark" | "light" | null;
    if (savedTheme) {
      setTheme(savedTheme);
      document.documentElement.classList.toggle("dark", savedTheme === "dark");
    }
  }, []);

  const toggleTheme = () => {
    const newTheme = theme === "dark" ? "light" : "dark";
    setTheme(newTheme);
    localStorage.setItem("theme", newTheme);
    document.documentElement.classList.toggle("dark", newTheme === "dark");
  };

  const isActive = (path: string) => pathname?.startsWith(path);

  return (
    <header className="fixed top-0 left-0 right-0 z-50 backdrop-blur-2xl bg-background/95 border-b border-border">
      <div className="container mx-auto px-6 py-4 flex items-center justify-between">
        <Link href="/" className="flex items-center gap-3 group">
          <div className="relative">
            <div className="absolute inset-0 bg-gradient-to-r from-blue-600 to-cyan-600 blur-lg opacity-50 group-hover:opacity-75 transition-opacity duration-300" />
            <Shield className="h-8 w-8 text-foreground relative z-10 group-hover:scale-110 transition-transform duration-300" />
          </div>
          <span className="text-xl font-bold text-foreground group-hover:text-blue-600 dark:group-hover:text-cyan-400 transition-colors duration-300">
            Guardy
          </span>
        </Link>

        <nav className="flex items-center gap-8">
          <Link
            href="/docs"
            className={`${
              isActive("/docs") ? "text-foreground" : "text-muted-foreground"
            } hover:text-foreground transition-all duration-200 relative group`}
          >
            Documentation
            <span
              className={`absolute -bottom-1 left-0 h-0.5 bg-gradient-to-r from-blue-500 to-cyan-500 transition-all duration-300 ${
                isActive("/docs") ? "w-full" : "w-0 group-hover:w-full"
              }`}
            />
          </Link>
          <Link
            href="/features"
            className={`${
              isActive("/features")
                ? "text-foreground"
                : "text-muted-foreground"
            } hover:text-foreground transition-all duration-200 relative group`}
          >
            Features
            <span
              className={`absolute -bottom-1 left-0 h-0.5 bg-gradient-to-r from-blue-500 to-cyan-500 transition-all duration-300 ${
                isActive("/features") ? "w-full" : "w-0 group-hover:w-full"
              }`}
            />
          </Link>
          <Link
            href="/compare"
            className={`${
              isActive("/compare") ? "text-foreground" : "text-muted-foreground"
            } hover:text-foreground transition-all duration-200 relative group`}
          >
            Compare
            <span
              className={`absolute -bottom-1 left-0 h-0.5 bg-gradient-to-r from-blue-500 to-cyan-500 transition-all duration-300 ${
                isActive("/compare") ? "w-full" : "w-0 group-hover:w-full"
              }`}
            />
          </Link>
          <Link
            href="/roadmap"
            className={`${
              isActive("/roadmap") ? "text-foreground" : "text-muted-foreground"
            } hover:text-foreground transition-all duration-200 relative group`}
          >
            Roadmap
            <span
              className={`absolute -bottom-1 left-0 h-0.5 bg-gradient-to-r from-blue-500 to-cyan-500 transition-all duration-300 ${
                isActive("/roadmap") ? "w-full" : "w-0 group-hover:w-full"
              }`}
            />
          </Link>
        </nav>

        <div className="flex items-center gap-4">
          <Button
            variant="ghost"
            size="icon"
            onClick={toggleTheme}
            className="text-muted-foreground hover:text-foreground border border-border hover:bg-accent transition-all duration-200"
          >
            {theme === "dark" ? (
              <Sun className="h-5 w-5" />
            ) : (
              <Moon className="h-5 w-5" />
            )}
          </Button>
          <Link
            href="https://gitlab.com/deepbrain.space/guardy"
            target="_blank"
          >
            <Button
              variant="ghost"
              size="icon"
              className="text-muted-foreground hover:text-foreground border border-border hover:bg-accent transition-all duration-200"
            >
              <GitBranch className="h-5 w-5" />
            </Button>
          </Link>
          <Link href="/docs/getting-started">
            <Button className="relative group overflow-hidden">
              <span className="absolute inset-0 bg-gradient-to-r from-blue-600 to-cyan-600 transition-all duration-300 group-hover:scale-105" />
              <span className="relative z-10 text-white font-medium">
                Get Started
              </span>
            </Button>
          </Link>
        </div>
      </div>
    </header>
  );
}
