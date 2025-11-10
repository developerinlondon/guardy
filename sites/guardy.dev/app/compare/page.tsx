"use client";

import { CheckCircle, XCircle, AlertCircle } from "lucide-react";
import Link from "next/link";
import { Button } from "@/components/ui/button";
import { Header } from "@/components/layout/header";
import { Footer } from "@/components/layout/footer";

export default function ComparePage() {
  return (
    <div className="min-h-screen bg-background">
      <Header />

      {/* Hero Section */}
      <section className="relative pt-24 pb-6 px-6">
        <div className="container mx-auto max-w-6xl text-center">
          <h1 className="text-4xl md:text-5xl font-bold mb-4">
            <span className="bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-400 dark:via-cyan-400 dark:to-purple-500 bg-clip-text text-transparent">
              How Guardy Compares
            </span>
          </h1>
          <p className="text-lg md:text-xl text-muted-foreground max-w-3xl mx-auto">
            The only tool that combines git hooks and secret scanning in one
            blazing-fast binary
          </p>
        </div>
      </section>

      {/* Hook Managers Comparison */}
      <section className="py-8 px-6">
        <div className="container mx-auto max-w-7xl">
          <h2 className="text-2xl md:text-3xl font-bold mb-6 text-center">
            <span className="text-foreground">Git Hook Managers</span>
          </h2>

          <div className="overflow-x-auto">
            <table className="w-full border-collapse">
              <thead>
                <tr className="border-b-2 border-border">
                  <th className="text-left py-4 px-4 text-foreground font-semibold">
                    Feature
                  </th>
                  <th className="text-center py-4 px-4 text-foreground font-semibold">
                    Guardy
                  </th>
                  <th className="text-center py-4 px-4 text-muted-foreground font-semibold">
                    Husky
                  </th>
                  <th className="text-center py-4 px-4 text-muted-foreground font-semibold">
                    pre-commit
                  </th>
                  <th className="text-center py-4 px-4 text-muted-foreground font-semibold">
                    Lefthook
                  </th>
                </tr>
              </thead>
              <tbody className="text-sm">
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Written In
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      Rust
                    </span>
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    TypeScript
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Python
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Go
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Performance
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      Fast
                    </span>
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Moderate
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Slow
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      Fast
                    </span>
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Binary Size
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      ~6-7 MB
                    </span>
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    N/A (npm)
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    N/A (pip)
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    ~8 MB
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Dependencies
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      None
                    </span>
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    None
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Python 3.8+
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    None
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Parallel Execution
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <AlertCircle className="h-5 w-5 text-yellow-600 dark:text-yellow-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Built-in Secret Scanning
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Built-in Hooks
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                </tr>
                <tr>
                  <td className="py-4 px-4 text-muted-foreground">
                    Language Support
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    JS/TS focused
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </section>

      {/* Secret Scanners Comparison */}
      <section className="py-8 px-6 bg-muted/30">
        <div className="container mx-auto max-w-7xl">
          <h2 className="text-2xl md:text-3xl font-bold mb-6 text-center">
            <span className="text-foreground">Secret Scanning Tools</span>
          </h2>

          <div className="overflow-x-auto">
            <table className="w-full border-collapse">
              <thead>
                <tr className="border-b-2 border-border">
                  <th className="text-left py-4 px-4 text-foreground font-semibold">
                    Feature
                  </th>
                  <th className="text-center py-4 px-4 text-foreground font-semibold">
                    Guardy
                  </th>
                  <th className="text-center py-4 px-4 text-muted-foreground font-semibold">
                    Gitleaks
                  </th>
                  <th className="text-center py-4 px-4 text-muted-foreground font-semibold">
                    TruffleHog
                  </th>
                  <th className="text-center py-4 px-4 text-muted-foreground font-semibold">
                    detect-secrets
                  </th>
                </tr>
              </thead>
              <tbody className="text-sm">
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Written In
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      Rust
                    </span>
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Go
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Go
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Python
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Performance
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      Blazing fast
                    </span>
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Fast
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Fast
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Slow
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Binary Size
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      ~6-7 MB
                    </span>
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    ~15 MB
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    ~40 MB
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    N/A (pip)
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Dependencies
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      None
                    </span>
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    None
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    None
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Python
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Pattern Detection
                  </td>
                  <td className="text-center py-4 px-4">
                    <span className="text-green-600 dark:text-green-400 font-semibold">
                      100+ patterns
                    </span>
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Extensive
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Extensive
                  </td>
                  <td className="text-center py-4 px-4 text-muted-foreground">
                    Moderate
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Git Hook Management
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-4 px-4 text-muted-foreground">
                    Built-in Hooks
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                </tr>
                <tr>
                  <td className="py-4 px-4 text-muted-foreground">
                    Parallel Execution
                  </td>
                  <td className="text-center py-4 px-4">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                  <td className="text-center py-4 px-4">
                    <XCircle className="h-5 w-5 text-red-600 dark:text-red-400 inline" />
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </section>

      {/* Key Differentiator */}
      <section className="py-8 px-6">
        <div className="container mx-auto max-w-4xl text-center">
          <h2 className="text-2xl md:text-3xl font-bold mb-4">
            <span className="text-foreground">The Guardy Advantage</span>
          </h2>
          <p className="text-lg text-muted-foreground mb-6">
            Unlike other tools that focus on either hooks OR secret scanning,
            Guardy combines both in a single, blazing-fast binary. No need to
            install multiple tools, manage multiple configurations, or deal with
            dependency conflicts.
          </p>
          <div className="grid md:grid-cols-3 gap-6 mt-8">
            <div className="p-6 border-2 border-border bg-slate-50 dark:bg-slate-800 rounded-lg">
              <h3 className="text-xl font-semibold mb-2 text-foreground">
                All-in-One
              </h3>
              <p className="text-muted-foreground">
                Hooks + Secret Scanning + Conventional Commits in one tool
              </p>
            </div>
            <div className="p-6 border-2 border-border bg-slate-50 dark:bg-slate-800 rounded-lg">
              <h3 className="text-xl font-semibold mb-2 text-foreground">
                Zero Dependencies
              </h3>
              <p className="text-muted-foreground">
                Single binary, no Node.js, Python, or Go required
              </p>
            </div>
            <div className="p-6 border-2 border-border bg-slate-50 dark:bg-slate-800 rounded-lg">
              <h3 className="text-xl font-semibold mb-2 text-foreground">
                Optimal Performance
              </h3>
              <p className="text-muted-foreground">
                Rust-powered with parallel execution for maximum efficiency
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* CTA Section */}
      <section className="py-12 px-6">
        <div className="container mx-auto max-w-4xl text-center">
          <h2 className="text-3xl md:text-4xl font-bold mb-6">
            Ready to simplify your workflow?
          </h2>
          <p className="text-xl text-muted-foreground mb-8">
            Replace multiple tools with one powerful solution
          </p>
          <Link href="/docs/getting-started">
            <Button
              size="lg"
              className="relative group px-8 py-6 overflow-hidden"
            >
              <div className="absolute inset-0 bg-gradient-to-r from-blue-600 via-cyan-600 to-blue-600 bg-size-200 animate-gradient-x" />
              <span className="relative z-10 text-white font-semibold text-lg">
                Get Started →
              </span>
            </Button>
          </Link>
        </div>
      </section>

      <Footer />
    </div>
  );
}
