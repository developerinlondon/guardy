"use client";

import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Card } from "@/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Header } from "@/components/layout/header";
import { Footer } from "@/components/layout/footer";
import {
  Shield,
  Zap,
  Lock,
  Users,
  GitBranch,
  Terminal,
  Check,
  Copy,
  ExternalLink,
  ChevronRight,
  Sparkles,
  Moon,
  Sun,
  Search,
  Box,
} from "lucide-react";
import { useState, useEffect } from "react";
import Link from "next/link";

export default function Home() {
  const [copied, setCopied] = useState(false);
  const [theme, setTheme] = useState<"dark" | "light">("dark");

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

  const copyToClipboard = (text: string) => {
    navigator.clipboard.writeText(text);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  return (
    <div className="min-h-screen bg-background text-foreground relative overflow-hidden transition-colors duration-300">
      {/* Grid pattern overlay */}
      <div className="fixed inset-0 bg-[url('/grid.svg')] bg-center [mask-image:linear-gradient(180deg,white,rgba(255,255,255,0))] opacity-50 dark:opacity-100" />

      <Header />

      {/* Hero Section - 2 Column Layout */}
      <main className="relative pt-24 pb-20">
        <div className="container mx-auto px-6">
          {/* Animated Badge - Centered above columns */}
          <div className="flex justify-center mb-12">
            <div className="relative group">
              <div className="absolute inset-0 bg-gradient-to-r from-blue-600 to-purple-600 rounded-full blur-md opacity-40 group-hover:opacity-60 transition-opacity" />
              <Badge className="relative bg-background/80 dark:bg-black/50 backdrop-blur-xl border border-border text-foreground px-6 py-2">
                <Sparkles className="h-4 w-4 mr-2 text-cyan-400" />
                <span className="font-medium">v0.2.3</span>
                <span className="mx-2 text-muted-foreground">•</span>
                <span className="text-muted-foreground">
                  Built-in Hooks Added
                </span>
              </Badge>
            </div>
          </div>

          <div className="grid lg:grid-cols-2 gap-12 lg:gap-16 items-start max-w-7xl mx-auto">
            {/* Left Column - Hero Content */}
            <div className="space-y-8">
              {/* Main heading */}
              <div className="space-y-6">
                <h1 className="text-5xl md:text-7xl font-bold leading-none">
                  <span className="flex items-center gap-4 mb-4">
                    <div className="relative">
                      <div className="absolute inset-0 bg-gradient-to-r from-blue-600 to-indigo-600 dark:from-blue-600 dark:to-cyan-600 blur-2xl opacity-60 dark:opacity-50" />
                      <Shield className="h-16 w-16 md:h-20 md:w-20 text-blue-900 dark:text-foreground relative z-10" />
                    </div>
                    <span className="text-blue-900 dark:text-foreground">
                      Guardy
                    </span>
                  </span>
                  <span className="block relative">
                    <span className="bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-400 dark:via-cyan-400 dark:to-purple-500 bg-clip-text text-transparent">
                      Protect Your Code
                    </span>
                  </span>
                </h1>
              </div>

              {/* Install command */}
              <div className="flex flex-col items-start">
                <div className="relative w-auto inline-block">
                  {/* Glow effect */}
                  <div className="absolute inset-0 bg-gradient-to-r from-blue-600/20 via-cyan-600/20 to-purple-600/20 blur-lg" />

                  {/* Main command container */}
                  <div className="relative group">
                    <div className="absolute inset-0 bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-600 dark:via-cyan-600 dark:to-purple-600 rounded-md opacity-80 blur-sm group-hover:blur-md transition-all duration-300" />
                    <div className="relative bg-card/80 backdrop-blur-2xl rounded-md px-3 py-1.5 border border-border group-hover:border-border/50 transition-all duration-300">
                      <div className="flex items-center gap-1.5">
                        <div className="relative flex-shrink-0">
                          <Terminal className="h-3.5 w-3.5 text-blue-600 dark:text-cyan-400" />
                          <div className="absolute inset-0 bg-blue-600 dark:bg-cyan-400 blur-md opacity-40" />
                        </div>
                        <code className="text-xs font-mono text-slate-900 dark:text-foreground">
                          curl guardy.run | sh
                        </code>
                        <Button
                          variant="ghost"
                          size="icon"
                          onClick={() =>
                            copyToClipboard("curl guardy.run | sh")
                          }
                          className="relative group/btn flex-shrink-0 h-5 w-5 p-0"
                        >
                          <div className="absolute inset-0 bg-gradient-to-r from-blue-600 to-cyan-600 rounded opacity-0 group-hover/btn:opacity-20 transition-opacity" />
                          {copied ? (
                            <Check className="h-2.5 w-2.5 text-green-400 relative z-10" />
                          ) : (
                            <Copy className="h-2.5 w-2.5 text-muted-foreground group-hover/btn:text-foreground relative z-10" />
                          )}
                        </Button>
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              {/* CTA Buttons */}
              <div className="flex flex-col sm:flex-row gap-4">
                <Link href="/docs/getting-started">
                  <Button
                    size="lg"
                    className="relative group px-8 py-6 overflow-hidden w-full sm:w-auto"
                  >
                    <div className="absolute inset-0 bg-gradient-to-r from-blue-600 via-cyan-600 to-blue-600 bg-size-200 animate-gradient-x" />
                    <span className="relative z-10 text-white font-semibold flex items-center gap-2">
                      Quick Start
                      <ChevronRight className="h-5 w-5 group-hover:translate-x-1 transition-transform" />
                    </span>
                  </Button>
                </Link>
                <Link
                  href="https://gitlab.com/deepbrain.space/guardy"
                  target="_blank"
                >
                  <Button
                    size="lg"
                    variant="outline"
                    className="relative group px-8 py-6 bg-background/60 backdrop-blur-xl border-border hover:border-border/50 w-full sm:w-auto"
                  >
                    <span className="absolute inset-0 bg-gradient-to-r from-transparent via-primary/5 to-transparent group-hover:via-primary/10 transition-all duration-300" />
                    <span className="relative z-10 flex items-center gap-2">
                      View on GitLab
                      <ExternalLink className="h-5 w-5" />
                    </span>
                  </Button>
                </Link>
              </div>
            </div>

            {/* Right Column - Taglines & Features */}
            <div className="space-y-8 lg:pt-8">
              <div className="space-y-4">
                <p className="text-xl md:text-2xl text-slate-700 dark:text-muted-foreground leading-relaxed font-medium">
                  Code Security Suite
                </p>
                <p className="text-lg text-slate-600 dark:text-muted-foreground/80 leading-relaxed">
                  Protect your codebase from leaks, violations and security
                  risks using git hooks, secrets scanner and secure file sync
                </p>
              </div>

              {/* Feature highlights */}
              <div className="space-y-6">
                <div className="flex items-start gap-4">
                  <div className="relative flex-shrink-0 mt-1">
                    <div className="absolute inset-0 bg-orange-600 dark:bg-orange-600 blur-lg opacity-40" />
                    <div className="h-6 w-6 text-2xl relative z-10 flex items-center justify-center">
                      🦀
                    </div>
                  </div>
                  <div>
                    <h3 className="font-semibold text-foreground mb-1">
                      Maximum Efficiency
                    </h3>
                    <p className="text-sm text-muted-foreground">
                      Fastest in the industry with single binary, zero
                      dependencies, parallel execution
                    </p>
                  </div>
                </div>

                <div className="flex items-start gap-4">
                  <div className="relative flex-shrink-0 mt-1">
                    <div className="absolute inset-0 bg-purple-600 dark:bg-purple-600 blur-lg opacity-40" />
                    <Search className="h-6 w-6 text-purple-600 dark:text-purple-400 relative z-10" />
                  </div>
                  <div>
                    <h3 className="font-semibold text-foreground mb-1">
                      Multi-Layer Protection
                    </h3>
                    <p className="text-sm text-muted-foreground">
                      Git hooks, 100+ secret patterns, and secure config sync in
                      one suite
                    </p>
                  </div>
                </div>

                <div className="flex items-start gap-4">
                  <div className="relative flex-shrink-0 mt-1">
                    <div className="absolute inset-0 bg-green-600 dark:bg-green-600 blur-lg opacity-40" />
                    <Sparkles className="h-6 w-6 text-green-600 dark:text-green-400 relative z-10" />
                  </div>
                  <div>
                    <h3 className="font-semibold text-foreground mb-1">
                      AI-Era Ready
                    </h3>
                    <p className="text-sm text-muted-foreground">
                      Enforce standards whether code is written by humans, AI
                      assistants, or both
                    </p>
                  </div>
                </div>
              </div>
            </div>
          </div>

          {/* Enhanced code example section */}
          <div className="mt-24 max-w-5xl mx-auto">
            <Tabs defaultValue="yaml" className="w-full">
              <TabsList className="grid w-full grid-cols-2 bg-slate-100 dark:bg-black/40 backdrop-blur-xl border border-slate-300 dark:border-white/10">
                <TabsTrigger
                  value="yaml"
                  className="data-[state=active]:bg-white data-[state=active]:shadow-sm text-slate-600 data-[state=active]:text-slate-900 dark:text-white/60 dark:data-[state=active]:text-white dark:data-[state=active]:bg-white/10 dark:data-[state=active]:border dark:data-[state=active]:border-white/20"
                >
                  Configuration
                </TabsTrigger>
                <TabsTrigger
                  value="usage"
                  className="data-[state=active]:bg-white data-[state=active]:shadow-sm text-slate-600 data-[state=active]:text-slate-900 dark:text-white/60 dark:data-[state=active]:text-white dark:data-[state=active]:bg-white/10 dark:data-[state=active]:border dark:data-[state=active]:border-white/20"
                >
                  Usage
                </TabsTrigger>
              </TabsList>

              <TabsContent value="yaml" className="mt-8">
                <div className="relative">
                  <div className="absolute inset-0 bg-gradient-to-r from-blue-600/10 to-purple-600/10 blur-3xl" />
                  <div className="relative bg-white dark:bg-slate-900 backdrop-blur-2xl border-2 border-slate-300 dark:border-slate-700 rounded-2xl p-8">
                    <pre className="text-base text-slate-900 dark:text-white/90 font-mono overflow-x-auto">
                      <code>
                        <span className="text-slate-500 dark:text-cyan-400">
                          # .guardy.yaml
                        </span>
                        {"\n"}
                        <span className="text-purple-600 dark:text-purple-400">
                          hooks:
                        </span>
                        {"\n"}
                        {"  "}
                        <span className="text-blue-600 dark:text-blue-400">
                          pre-commit:
                        </span>
                        {"\n"}
                        {"    "}
                        <span className="text-green-600 dark:text-green-400">
                          builtin:
                        </span>{" "}
                        <span className="text-amber-600 dark:text-yellow-400">
                          [
                        </span>
                        {'"scan_secrets"'}
                        <span className="text-amber-600 dark:text-yellow-400">
                          ]
                        </span>
                        {"\n"}
                        {"    "}
                        <span className="text-green-600 dark:text-green-400">
                          commands:
                        </span>
                        {"\n"}
                        {"      "}
                        <span className="text-blue-600 dark:text-blue-400">
                          format:
                        </span>
                        {"\n"}
                        {"        "}
                        <span className="text-green-600 dark:text-green-400">
                          run:
                        </span>{" "}
                        dprint fmt
                        {"\n"}
                        {"        "}
                        <span className="text-green-600 dark:text-green-400">
                          glob:
                        </span>{" "}
                        <span className="text-amber-600 dark:text-yellow-400">
                          [
                        </span>
                        {'"*.{ts,js,json,md}"'}
                        <span className="text-amber-600 dark:text-yellow-400">
                          ]
                        </span>
                        {"\n"}
                        {"        "}
                        <span className="text-green-600 dark:text-green-400">
                          stage_fixed:
                        </span>{" "}
                        <span className="text-orange-600 dark:text-orange-400">
                          true
                        </span>
                        {"\n"}
                        {"\n"}
                        {"  "}
                        <span className="text-blue-600 dark:text-blue-400">
                          commit-msg:
                        </span>
                        {"\n"}
                        {"    "}
                        <span className="text-green-600 dark:text-green-400">
                          builtin:
                        </span>{" "}
                        <span className="text-amber-600 dark:text-yellow-400">
                          [
                        </span>
                        {'"conventional_commits"'}
                        <span className="text-amber-600 dark:text-yellow-400">
                          ]
                        </span>
                        {"\n"}
                        {"\n"}
                        <span className="text-purple-600 dark:text-purple-400">
                          settings:
                        </span>
                        {"\n"}
                        {"  "}
                        <span className="text-green-600 dark:text-green-400">
                          max_workers:
                        </span>{" "}
                        <span className="text-orange-600 dark:text-orange-400">
                          4
                        </span>
                      </code>
                    </pre>
                  </div>
                </div>
              </TabsContent>

              <TabsContent value="usage" className="mt-8">
                <div className="relative">
                  <div className="absolute inset-0 bg-gradient-to-r from-cyan-600/10 to-blue-600/10 blur-3xl" />
                  <div className="relative bg-white dark:bg-slate-900 backdrop-blur-2xl border-2 border-slate-300 dark:border-slate-700 rounded-2xl p-8">
                    <pre className="text-base text-slate-900 dark:text-white/90 font-mono overflow-x-auto">
                      <code>
                        <span className="text-slate-500 dark:text-cyan-400">
                          # Initialize in your project
                        </span>
                        {"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          $
                        </span>{" "}
                        guardy init
                        {"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          ✓
                        </span>{" "}
                        Created .guardy.yaml{"\n"}
                        {"\n"}
                        <span className="text-slate-500 dark:text-cyan-400">
                          # Install git hooks
                        </span>
                        {"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          $
                        </span>{" "}
                        guardy hooks install{"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          ✓
                        </span>{" "}
                        Installed pre-commit hook{"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          ✓
                        </span>{" "}
                        Installed commit-msg hook{"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          ✓
                        </span>{" "}
                        Installed pre-push hook{"\n"}
                        {"\n"}
                        <span className="text-slate-500 dark:text-cyan-400">
                          # That&apos;s it! Guardy now protects your commits
                        </span>
                        {"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          $
                        </span>{" "}
                        git commit -m &quot;feat: add new feature&quot;{"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          ✓
                        </span>{" "}
                        secret-scan: No secrets found{" "}
                        <span className="text-slate-400 dark:text-white/40">
                          (12ms)
                        </span>
                        {"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          ✓
                        </span>{" "}
                        format: 3 files formatted{" "}
                        <span className="text-slate-400 dark:text-white/40">
                          (45ms)
                        </span>
                        {"\n"}
                        <span className="text-green-600 dark:text-green-400">
                          ✓
                        </span>{" "}
                        conventional: Valid commit message{" "}
                        <span className="text-slate-400 dark:text-white/40">
                          (3ms)
                        </span>
                      </code>
                    </pre>
                  </div>
                </div>
              </TabsContent>
            </Tabs>
          </div>
        </div>
      </main>

      <Footer />
    </div>
  );
}
