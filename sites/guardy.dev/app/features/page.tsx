"use client";

import {
  Zap,
  Lock,
  Globe,
  Layers,
  GitBranch,
  CheckCircle,
  Terminal,
} from "lucide-react";
import Link from "next/link";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Header } from "@/components/layout/header";
import { Footer } from "@/components/layout/footer";

export default function FeaturesPage() {
  const features = [
    {
      icon: "🦀",
      title: "Maximum Efficiency",
      description:
        "Fastest in the industry with single binary, zero dependencies, and parallel execution. Written in Rust for maximum performance, efficiency and safety.",
      color: "from-orange-600 to-red-600",
      iconColor: "text-orange-600",
    },
    {
      icon: Lock,
      title: "Built-in Secret Scanning",
      description:
        "100+ patterns detect AWS keys, tokens, passwords, and more automatically. Stop secrets before they leak.",
      color: "from-purple-600 to-pink-600",
      iconColor: "text-purple-600",
    },
    {
      icon: Zap,
      title: "Zero Configuration",
      description:
        "Works out of the box with sensible defaults. Get started in seconds with no complex setup required.",
      color: "from-blue-600 to-cyan-600",
      iconColor: "text-blue-600",
    },
    {
      icon: GitBranch,
      title: "Custom Hooks",
      description:
        "Define your own pre-commit, commit-msg, and pre-push hooks. Full control over your workflow.",
      color: "from-green-600 to-teal-600",
      iconColor: "text-green-600",
    },
    {
      icon: Layers,
      title: "Parallel Execution",
      description:
        "Run multiple hooks simultaneously for maximum speed. Your workflow shouldn't slow you down.",
      color: "from-indigo-600 to-purple-600",
      iconColor: "text-indigo-600",
    },
    {
      icon: CheckCircle,
      title: "Conventional Commits",
      description:
        "Built-in validation for standardized commit messages. Maintain clean, consistent git history.",
      color: "from-cyan-600 to-blue-600",
      iconColor: "text-cyan-600",
    },
    {
      icon: Globe,
      title: "Language Agnostic",
      description:
        "Works with any programming language or framework. One tool for all your projects.",
      color: "from-pink-600 to-rose-600",
      iconColor: "text-pink-600",
    },
    {
      icon: Terminal,
      title: "Single Binary",
      description:
        "No dependencies, no runtime required. Just download and run - it's that simple.",
      color: "from-yellow-600 to-orange-600",
      iconColor: "text-yellow-600",
    },
    {
      icon: Globe,
      title: "Secure File Synchronization",
      description:
        "Sync protected security configurations and policies across multiple repositories. Ensure uniform protection standards across your codebase.",
      color: "from-emerald-600 to-teal-600",
      iconColor: "text-emerald-600",
    },
  ];

  return (
    <div className="min-h-screen bg-background">
      <Header />

      {/* Hero Section */}
      <section className="relative pt-24 pb-6 px-6">
        <div className="container mx-auto max-w-6xl text-center">
          <h1 className="text-4xl md:text-5xl font-bold mb-4">
            <span className="bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-400 dark:via-cyan-400 dark:to-purple-500 bg-clip-text text-transparent">
              Powerful Features
            </span>
          </h1>
          <p className="text-lg md:text-xl text-muted-foreground max-w-3xl mx-auto">
            Integrated security layers that protect your codebase while
            maintaining maximum efficiency
          </p>
        </div>
      </section>

      {/* Features Grid */}
      <section className="py-8 px-6">
        <div className="container mx-auto max-w-7xl">
          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-8">
            {features.map((feature, index) => (
              <Card
                key={index}
                className="relative group p-8 border-2 bg-slate-50 dark:bg-slate-800 backdrop-blur-xl hover:bg-white dark:hover:bg-slate-700 transition-all duration-300 hover:scale-105"
              >
                <div
                  className={`absolute inset-0 bg-gradient-to-br ${feature.color} opacity-0 group-hover:opacity-10 rounded-xl transition-opacity duration-300`}
                />
                <div className="relative">
                  <div className="flex items-center gap-3 mb-3">
                    {typeof feature.icon === "string" ? (
                      <div className="text-2xl">{feature.icon}</div>
                    ) : (
                      <feature.icon
                        className={`h-6 w-6 ${feature.iconColor}`}
                        strokeWidth={2}
                      />
                    )}
                    <h3 className="text-xl font-semibold text-foreground">
                      {feature.title}
                    </h3>
                  </div>
                  <p className="text-muted-foreground leading-relaxed">
                    {feature.description}
                  </p>
                </div>
              </Card>
            ))}
          </div>
        </div>
      </section>

      {/* CTA Section */}
      <section className="py-12 px-6">
        <div className="container mx-auto max-w-4xl text-center">
          <h2 className="text-3xl md:text-4xl font-bold mb-6">
            Ready to protect your code?
          </h2>
          <p className="text-xl text-muted-foreground mb-8">
            Get started with Guardy in less than a minute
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
