"use client";

import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Card } from "@/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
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
      {/* Animated gradient orbs for Web3 feel */}
      <div className="fixed inset-0 overflow-hidden">
        <div className="absolute -top-40 -right-40 w-80 h-80 bg-purple-400 dark:bg-purple-600 rounded-full mix-blend-multiply dark:mix-blend-screen filter blur-3xl opacity-50 dark:opacity-20 animate-float" />
        <div className="absolute -bottom-40 -left-40 w-80 h-80 bg-blue-400 dark:bg-blue-600 rounded-full mix-blend-multiply dark:mix-blend-screen filter blur-3xl opacity-50 dark:opacity-20 animate-float-delayed" />
        <div className="absolute top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 w-96 h-96 bg-indigo-400 dark:bg-cyan-600 rounded-full mix-blend-multiply dark:mix-blend-screen filter blur-3xl opacity-40 dark:opacity-10 animate-pulse" />
      </div>

      {/* Grid pattern overlay */}
      <div className="fixed inset-0 bg-[url('/grid.svg')] bg-center [mask-image:linear-gradient(180deg,white,rgba(255,255,255,0))] opacity-50 dark:opacity-100" />

      {/* Ultra-modern glassmorphic header */}
      <header className="fixed top-0 left-0 right-0 z-50 backdrop-blur-2xl bg-background/95 border-b border-border">
        <div className="container mx-auto px-6 py-4 flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className="relative">
              <div className="absolute inset-0 bg-gradient-to-r from-blue-600 to-cyan-600 blur-lg opacity-50" />
              <Shield className="h-8 w-8 text-foreground relative z-10" />
            </div>
            <span className="text-xl font-bold text-foreground">Guardy</span>
          </div>

          <nav className="flex items-center gap-8">
            <Link
              href="/docs"
              className="text-muted-foreground hover:text-foreground transition-all duration-200 relative group"
            >
              Documentation
              <span className="absolute -bottom-1 left-0 w-0 h-0.5 bg-gradient-to-r from-blue-500 to-cyan-500 group-hover:w-full transition-all duration-300" />
            </Link>
            <Link
              href="/features"
              className="text-muted-foreground hover:text-foreground transition-all duration-200 relative group"
            >
              Features
              <span className="absolute -bottom-1 left-0 w-0 h-0.5 bg-gradient-to-r from-blue-500 to-cyan-500 group-hover:w-full transition-all duration-300" />
            </Link>
            <Link
              href="/roadmap"
              className="text-muted-foreground hover:text-foreground transition-all duration-200 relative group"
            >
              Roadmap
              <span className="absolute -bottom-1 left-0 w-0 h-0.5 bg-gradient-to-r from-blue-500 to-cyan-500 group-hover:w-full transition-all duration-300" />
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

      {/* Hero Section */}
      <main className="relative pt-24 pb-20">
        <div className="container mx-auto px-6">
          {/* Animated Badge */}
          <div className="flex justify-center mb-8">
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

          {/* Main heading with enhanced typography */}
          <div className="text-center max-w-5xl mx-auto mb-8">
            <h1 className="text-6xl md:text-8xl font-bold mb-8 leading-none">
              <span className="flex items-center justify-center gap-6 mb-4">
                <div className="relative">
                  <div className="absolute inset-0 bg-gradient-to-r from-blue-600 to-indigo-600 dark:from-blue-600 dark:to-cyan-600 blur-2xl opacity-60 dark:opacity-50" />
                  <Shield className="h-20 w-20 md:h-28 md:w-28 text-blue-900 dark:text-foreground relative z-10" />
                </div>
                <span className="text-blue-900 dark:text-foreground">
                  Guardy
                </span>
              </span>
              <span className="block relative mt-6">
                <span className="bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-400 dark:via-cyan-400 dark:to-purple-500 bg-clip-text text-transparent">
                  Protect Your Code
                </span>
                <div className="absolute -inset-x-4 -inset-y-2 bg-gradient-to-r from-blue-600/20 to-purple-600/20 blur-2xl" />
              </span>
            </h1>
            <p className="text-xl md:text-2xl text-slate-700 dark:text-muted-foreground mb-4 max-w-3xl mx-auto leading-relaxed font-medium">
              Built for Heavy-Duty Performance, Efficiency and Optimal Coding
              for AI-Assisted Coding Teams
            </p>
            <p className="text-lg md:text-xl text-slate-600 dark:text-muted-foreground/80 max-w-3xl mx-auto leading-relaxed">
              Enforce Security & Standards in Development, Stop Secrets before
              they Leak
            </p>
          </div>

          {/* Enhanced one-line install command */}
          <div className="flex flex-col items-center mb-16">
            <div className="relative max-w-xl">
              {/* Glow effect */}
              <div className="absolute inset-0 bg-gradient-to-r from-blue-600/20 via-cyan-600/20 to-purple-600/20 blur-2xl" />

              {/* Main command container */}
              <div className="relative group">
                <div className="absolute inset-0 bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-600 dark:via-cyan-600 dark:to-purple-600 rounded-xl opacity-80 blur-sm group-hover:blur-md transition-all duration-300" />
                <div className="relative bg-card/80 backdrop-blur-2xl rounded-xl px-6 py-4 border border-border group-hover:border-border/50 transition-all duration-300">
                  <div className="flex items-center justify-center gap-3">
                    <div className="relative flex-shrink-0">
                      <Terminal className="h-5 w-5 text-blue-600 dark:text-cyan-400" />
                      <div className="absolute inset-0 bg-blue-600 dark:bg-cyan-400 blur-lg opacity-40" />
                    </div>
                    <code className="text-base md:text-lg font-mono text-slate-900 dark:text-foreground">
                      curl guardy.run | sh
                    </code>
                    <Button
                      variant="ghost"
                      size="icon"
                      onClick={() => copyToClipboard("curl guardy.run | sh")}
                      className="relative group/btn flex-shrink-0 h-8 w-8"
                    >
                      <div className="absolute inset-0 bg-gradient-to-r from-blue-600 to-cyan-600 rounded-lg opacity-0 group-hover/btn:opacity-20 transition-opacity" />
                      {copied ? (
                        <Check className="h-4 w-4 text-green-400 relative z-10" />
                      ) : (
                        <Copy className="h-4 w-4 text-muted-foreground group-hover/btn:text-foreground relative z-10" />
                      )}
                    </Button>
                  </div>
                </div>
              </div>
            </div>

            <div className="flex flex-col sm:flex-row items-center justify-center gap-3 sm:gap-6 mt-6 text-sm">
              <span className="text-slate-600 dark:text-muted-foreground">
                Also available via:
              </span>
              <code className="text-blue-600 dark:text-cyan-400/80 bg-card/60 backdrop-blur-xl px-3 py-1.5 rounded-lg border border-blue-300 dark:border-cyan-400/20">
                mise use -g gitlab:deepbrain.space/guardy
              </code>
              <code className="text-blue-600 dark:text-cyan-400/80 bg-card/60 backdrop-blur-xl px-3 py-1.5 rounded-lg border border-blue-300 dark:border-cyan-400/20">
                cargo install guardy
              </code>
            </div>
          </div>

          {/* CTA Buttons with enhanced styling */}
          <div className="flex flex-col sm:flex-row gap-6 justify-center mb-24">
            <Link href="/docs/quick-start">
              <Button
                size="lg"
                className="relative group px-8 py-6 overflow-hidden"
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
                className="relative group px-8 py-6 bg-black/40 backdrop-blur-xl border-white/20 hover:border-white/40 text-white"
              >
                <span className="absolute inset-0 bg-gradient-to-r from-white/0 via-white/5 to-white/0 group-hover:via-white/10 transition-all duration-300" />
                <span className="relative z-10 flex items-center gap-2">
                  View on GitLab
                  <ExternalLink className="h-5 w-5" />
                </span>
              </Button>
            </Link>
          </div>

          {/* Enhanced feature cards with Web3 glass morphism */}
          <div className="grid md:grid-cols-3 gap-8 max-w-6xl mx-auto">
            <div className="relative group">
              <div className="absolute inset-0 bg-gradient-to-r from-blue-600/20 to-cyan-600/20 rounded-2xl blur-xl group-hover:blur-2xl transition-all duration-300" />
              <Card className="relative bg-black/40 backdrop-blur-2xl border border-white/10 p-8 rounded-2xl hover:border-white/20 transition-all duration-300">
                <div className="relative mb-6">
                  <div className="absolute inset-0 bg-gradient-to-r from-blue-600 to-cyan-600 blur-2xl opacity-40" />
                  <div className="relative w-14 h-14 bg-gradient-to-br from-blue-600/20 to-cyan-600/20 rounded-xl flex items-center justify-center border border-blue-500/30">
                    <Zap className="h-7 w-7 text-cyan-400" />
                  </div>
                </div>
                <h3 className="text-xl font-bold text-white mb-3">
                  Rust-Powered Speed
                </h3>
                <p className="text-white/60 leading-relaxed">
                  10-100x faster than Python/Node alternatives. Parallel
                  execution. Zero runtime overhead. Hooks complete in
                  microseconds.
                </p>
              </Card>
            </div>

            <div className="relative group">
              <div className="absolute inset-0 bg-gradient-to-r from-purple-600/20 to-pink-600/20 rounded-2xl blur-xl group-hover:blur-2xl transition-all duration-300" />
              <Card className="relative bg-black/40 backdrop-blur-2xl border border-white/10 p-8 rounded-2xl hover:border-white/20 transition-all duration-300">
                <div className="relative mb-6">
                  <div className="absolute inset-0 bg-gradient-to-r from-purple-600 to-pink-600 blur-2xl opacity-40" />
                  <div className="relative w-14 h-14 bg-gradient-to-br from-purple-600/20 to-pink-600/20 rounded-xl flex items-center justify-center border border-purple-500/30">
                    <Lock className="h-7 w-7 text-purple-400" />
                  </div>
                </div>
                <h3 className="text-xl font-bold text-white mb-3">
                  Built-in Secret Scanning
                </h3>
                <p className="text-white/60 leading-relaxed">
                  100+ patterns detect AWS keys, tokens, passwords and more. No
                  gitleaks needed. Block secrets before they leak.
                </p>
              </Card>
            </div>

            <div className="relative group">
              <div className="absolute inset-0 bg-gradient-to-r from-pink-600/20 to-orange-600/20 rounded-2xl blur-xl group-hover:blur-2xl transition-all duration-300" />
              <Card className="relative bg-black/40 backdrop-blur-2xl border border-white/10 p-8 rounded-2xl hover:border-white/20 transition-all duration-300">
                <div className="relative mb-6">
                  <div className="absolute inset-0 bg-gradient-to-r from-pink-600 to-orange-600 blur-2xl opacity-40" />
                  <div className="relative w-14 h-14 bg-gradient-to-br from-pink-600/20 to-orange-600/20 rounded-xl flex items-center justify-center border border-pink-500/30">
                    <Users className="h-7 w-7 text-pink-400" />
                  </div>
                </div>
                <h3 className="text-xl font-bold text-white mb-3">
                  AI-Assisted Ready
                </h3>
                <p className="text-white/60 leading-relaxed">
                  Optimized for AI coding workflows. Single binary, zero
                  dependencies. Works with any language or framework.
                </p>
              </Card>
            </div>
          </div>

          {/* Enhanced code example section */}
          <div className="mt-32 max-w-5xl mx-auto">
            <div className="text-center mb-12">
              <h2 className="text-4xl font-bold text-white mb-4">
                Simple Configuration
              </h2>
              <p className="text-white/60 text-lg">
                Set up once, protect forever
              </p>
            </div>

            <Tabs defaultValue="yaml" className="w-full">
              <TabsList className="grid w-full grid-cols-2 bg-black/40 backdrop-blur-xl border border-white/10">
                <TabsTrigger
                  value="yaml"
                  className="data-[state=active]:bg-gradient-to-r data-[state=active]:from-blue-600/20 data-[state=active]:to-cyan-600/20 data-[state=active]:border-white/20 text-white/60 data-[state=active]:text-white"
                >
                  Configuration
                </TabsTrigger>
                <TabsTrigger
                  value="usage"
                  className="data-[state=active]:bg-gradient-to-r data-[state=active]:from-blue-600/20 data-[state=active]:to-cyan-600/20 data-[state=active]:border-white/20 text-white/60 data-[state=active]:text-white"
                >
                  Usage
                </TabsTrigger>
              </TabsList>

              <TabsContent value="yaml" className="mt-8">
                <div className="relative">
                  <div className="absolute inset-0 bg-gradient-to-r from-blue-600/10 to-purple-600/10 blur-3xl" />
                  <div className="relative bg-black/60 backdrop-blur-2xl border border-white/10 rounded-2xl p-8">
                    <pre className="text-base text-white/90 font-mono overflow-x-auto">
                      <code>
                        <span className="text-cyan-400"># .guardy.yaml</span>
                        {"\n"}
                        <span className="text-purple-400">hooks:</span>
                        {"\n"}
                        {"  "}
                        <span className="text-blue-400">pre-commit:</span>
                        {"\n"}
                        {"    "}
                        <span className="text-green-400">builtin:</span>{" "}
                        <span className="text-yellow-400">[</span>
                        {'"scan_secrets"'}
                        <span className="text-yellow-400">]</span>
                        {"\n"}
                        {"    "}
                        <span className="text-green-400">commands:</span>
                        {"\n"}
                        {"      "}
                        <span className="text-blue-400">format:</span>
                        {"\n"}
                        {"        "}
                        <span className="text-green-400">run:</span> dprint fmt
                        {"\n"}
                        {"        "}
                        <span className="text-green-400">glob:</span>{" "}
                        <span className="text-yellow-400">[</span>
                        {'"*.{ts,js,json,md}"'}
                        <span className="text-yellow-400">]</span>
                        {"\n"}
                        {"        "}
                        <span className="text-green-400">
                          stage_fixed:
                        </span>{" "}
                        <span className="text-orange-400">true</span>
                        {"\n"}
                        {"\n"}
                        {"  "}
                        <span className="text-blue-400">commit-msg:</span>
                        {"\n"}
                        {"    "}
                        <span className="text-green-400">builtin:</span>{" "}
                        <span className="text-yellow-400">[</span>
                        {'"conventional_commits"'}
                        <span className="text-yellow-400">]</span>
                        {"\n"}
                        {"\n"}
                        <span className="text-purple-400">settings:</span>
                        {"\n"}
                        {"  "}
                        <span className="text-green-400">
                          max_workers:
                        </span>{" "}
                        <span className="text-orange-400">4</span>
                      </code>
                    </pre>
                  </div>
                </div>
              </TabsContent>

              <TabsContent value="usage" className="mt-8">
                <div className="relative">
                  <div className="absolute inset-0 bg-gradient-to-r from-cyan-600/10 to-blue-600/10 blur-3xl" />
                  <div className="relative bg-black/60 backdrop-blur-2xl border border-white/10 rounded-2xl p-8">
                    <pre className="text-base text-white/90 font-mono overflow-x-auto">
                      <code>
                        <span className="text-cyan-400">
                          # Initialize in your project
                        </span>
                        {"\n"}
                        <span className="text-green-400">$</span> guardy init
                        {"\n"}
                        <span className="text-green-400">✓</span> Created
                        .guardy.yaml{"\n"}
                        {"\n"}
                        <span className="text-cyan-400">
                          # Install git hooks
                        </span>
                        {"\n"}
                        <span className="text-green-400">$</span> guardy hooks
                        install{"\n"}
                        <span className="text-green-400">✓</span> Installed
                        pre-commit hook{"\n"}
                        <span className="text-green-400">✓</span> Installed
                        commit-msg hook{"\n"}
                        <span className="text-green-400">✓</span> Installed
                        pre-push hook{"\n"}
                        {"\n"}
                        <span className="text-cyan-400">
                          # That&apos;s it! Guardy now protects your commits
                        </span>
                        {"\n"}
                        <span className="text-green-400">$</span> git commit -m
                        &quot;feat: add new feature&quot;{"\n"}
                        <span className="text-green-400">✓</span> secret-scan:
                        No secrets found{" "}
                        <span className="text-white/40">(12ms)</span>
                        {"\n"}
                        <span className="text-green-400">✓</span> format: 3
                        files formatted{" "}
                        <span className="text-white/40">(45ms)</span>
                        {"\n"}
                        <span className="text-green-400">✓</span> conventional:
                        Valid commit message{" "}
                        <span className="text-white/40">(3ms)</span>
                      </code>
                    </pre>
                  </div>
                </div>
              </TabsContent>
            </Tabs>
          </div>
        </div>
      </main>

      {/* Footer */}
      <footer className="relative border-t border-border bg-background/50 backdrop-blur-xl">
        <div className="container mx-auto px-6 py-12">
          <div className="grid grid-cols-1 md:grid-cols-4 gap-8">
            {/* Brand */}
            <div className="space-y-4">
              <div className="flex items-center gap-3">
                <Shield className="h-6 w-6 text-blue-600 dark:text-foreground" />
                <span className="text-lg font-bold text-foreground">
                  Guardy
                </span>
              </div>
              <p className="text-sm text-muted-foreground">
                Fast, secure git hooks in Rust with built-in secret scanning.
              </p>
            </div>

            {/* Documentation */}
            <div className="space-y-4">
              <h3 className="font-semibold text-foreground">Documentation</h3>
              <ul className="space-y-2 text-sm">
                <li>
                  <Link
                    href="/docs"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    Introduction
                  </Link>
                </li>
                <li>
                  <Link
                    href="/docs/getting-started"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    Getting Started
                  </Link>
                </li>
                <li>
                  <Link
                    href="/docs/configuration"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    Configuration
                  </Link>
                </li>
                <li>
                  <Link
                    href="/docs/cli"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    CLI Reference
                  </Link>
                </li>
              </ul>
            </div>

            {/* Resources */}
            <div className="space-y-4">
              <h3 className="font-semibold text-foreground">Resources</h3>
              <ul className="space-y-2 text-sm">
                <li>
                  <Link
                    href="/roadmap"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    Roadmap
                  </Link>
                </li>
                <li>
                  <Link
                    href="https://gitlab.com/deepbrain.space/guardy/-/issues"
                    target="_blank"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    Issues
                  </Link>
                </li>
                <li>
                  <Link
                    href="https://gitlab.com/deepbrain.space/guardy/-/blob/main/CHANGELOG.md"
                    target="_blank"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    Changelog
                  </Link>
                </li>
                <li>
                  <Link
                    href="https://crates.io/crates/guardy"
                    target="_blank"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    crates.io
                  </Link>
                </li>
              </ul>
            </div>

            {/* Community */}
            <div className="space-y-4">
              <h3 className="font-semibold text-foreground">Community</h3>
              <ul className="space-y-2 text-sm">
                <li>
                  <Link
                    href="https://gitlab.com/deepbrain.space/guardy"
                    target="_blank"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    GitLab
                  </Link>
                </li>
                <li>
                  <Link
                    href="https://gitlab.com/deepbrain.space"
                    target="_blank"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    DeepBrain Space
                  </Link>
                </li>
                <li>
                  <a
                    href="mailto:nayeem@deepbrain.space"
                    className="text-muted-foreground hover:text-foreground transition-colors"
                  >
                    Contact
                  </a>
                </li>
              </ul>
            </div>
          </div>

          {/* Bottom bar */}
          <div className="mt-12 pt-8 border-t border-border flex flex-col md:flex-row justify-between items-center gap-4">
            <p className="text-sm text-muted-foreground">
              © {new Date().getFullYear()} DeepBrain Space. MIT License.
            </p>
            <div className="flex items-center gap-6 text-sm text-muted-foreground">
              <Link
                href="https://gitlab.com/deepbrain.space/guardy/-/blob/main/LICENSE"
                target="_blank"
                className="hover:text-foreground transition-colors"
              >
                License
              </Link>
            </div>
          </div>
        </div>
      </footer>
    </div>
  );
}
