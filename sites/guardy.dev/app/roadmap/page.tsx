"use client";

import { CheckCircle, Clock, Lightbulb, ExternalLink } from "lucide-react";
import Link from "next/link";
import { Card } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Header } from "@/components/layout/header";
import { Footer } from "@/components/layout/footer";

export default function RoadmapPage() {
  const released = [
    "Core git hook engine",
    "Built-in secret scanning",
    "Conventional commit validation",
    "Parallel hook execution",
    "Custom command hooks",
  ];

  const inProgress = ["Documentation RAG", "AI interface", "MCP Server"];

  const planned = [
    "Cloud-based Secret Scanning",
    "GitHub/GitLab App Integration",
    "Enterprise Plans",
  ];

  return (
    <div className="min-h-screen bg-background">
      <Header />

      {/* Hero Section */}
      <section className="relative pt-24 pb-6 px-6">
        <div className="container mx-auto max-w-6xl text-center">
          <h1 className="text-4xl md:text-5xl font-bold mb-4">
            <span className="bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-400 dark:via-cyan-400 dark:to-purple-500 bg-clip-text text-transparent">
              Roadmap
            </span>
          </h1>
          <p className="text-lg md:text-xl text-muted-foreground max-w-3xl mx-auto">
            Our vision for the future of code security and protected codebases
          </p>
        </div>
      </section>

      {/* Timeline - 3 Column Layout */}
      <section className="py-8 px-6">
        <div className="container mx-auto max-w-7xl">
          <div className="grid md:grid-cols-3 gap-8">
            {/* Released */}
            <Card className="relative p-6 border-2 bg-slate-50 dark:bg-slate-800 backdrop-blur-xl hover:bg-white dark:hover:bg-slate-700 transition-all duration-300 hover:scale-105">
              <div className="flex items-center justify-center h-12 w-12 rounded-full bg-gradient-to-br from-green-600 to-emerald-600 mx-auto mb-4">
                <CheckCircle className="h-6 w-6 text-white" />
              </div>
              <div className="text-center mb-4">
                <h2 className="text-2xl font-bold text-foreground mb-2">
                  Released
                </h2>
                <Badge className="bg-green-600/20 text-green-600 dark:text-green-400 border-green-600/30">
                  v0.2
                </Badge>
              </div>
              <ul className="space-y-2">
                {released.map((item, index) => (
                  <li key={index} className="flex items-start gap-3">
                    <CheckCircle className="h-5 w-5 text-green-600 dark:text-green-400 flex-shrink-0 mt-0.5" />
                    <span className="text-sm text-muted-foreground">
                      {item}
                    </span>
                  </li>
                ))}
              </ul>
            </Card>

            {/* In Progress */}
            <Card className="relative p-6 border-2 bg-slate-50 dark:bg-slate-800 backdrop-blur-xl hover:bg-white dark:hover:bg-slate-700 transition-all duration-300 hover:scale-105">
              <div className="flex items-center justify-center h-12 w-12 rounded-full bg-gradient-to-br from-blue-600 to-cyan-600 mx-auto mb-4">
                <Clock className="h-6 w-6 text-white" />
              </div>
              <div className="text-center mb-4">
                <h2 className="text-2xl font-bold text-foreground mb-2">
                  In Progress
                </h2>
                <Badge className="bg-blue-600/20 text-blue-600 dark:text-blue-400 border-blue-600/30">
                  v0.3
                </Badge>
              </div>
              <ul className="space-y-2">
                {inProgress.map((item, index) => (
                  <li key={index} className="flex items-start gap-3">
                    <Clock className="h-5 w-5 text-blue-600 dark:text-blue-400 flex-shrink-0 mt-0.5" />
                    <span className="text-sm text-muted-foreground">
                      {item}
                    </span>
                  </li>
                ))}
              </ul>
            </Card>

            {/* Planned */}
            <Card className="relative p-6 border-2 bg-slate-50 dark:bg-slate-800 backdrop-blur-xl hover:bg-white dark:hover:bg-slate-700 transition-all duration-300 hover:scale-105">
              <div className="flex items-center justify-center h-12 w-12 rounded-full bg-gradient-to-br from-purple-600 to-pink-600 mx-auto mb-4">
                <Lightbulb className="h-6 w-6 text-white" />
              </div>
              <div className="text-center mb-4">
                <h2 className="text-2xl font-bold text-foreground mb-2">
                  Planned
                </h2>
                <Badge className="bg-purple-600/20 text-purple-600 dark:text-purple-400 border-purple-600/30">
                  v0.4+
                </Badge>
              </div>
              <ul className="space-y-2">
                {planned.map((item, index) => (
                  <li key={index} className="flex items-start gap-3">
                    <Lightbulb className="h-5 w-5 text-purple-600 dark:text-purple-400 flex-shrink-0 mt-0.5" />
                    <span className="text-sm text-muted-foreground">
                      {item}
                    </span>
                  </li>
                ))}
              </ul>
            </Card>
          </div>
        </div>
      </section>

      {/* Community Input Section */}
      <section className="py-12 px-6 bg-muted/30">
        <div className="container mx-auto max-w-4xl">
          <Card className="p-12 border-2 bg-slate-50 dark:bg-slate-800 backdrop-blur-xl text-center hover:bg-white dark:hover:bg-slate-700 transition-all duration-300 hover:scale-105">
            <h2 className="text-3xl font-bold mb-4 text-foreground">
              Shape the Future of Guardy
            </h2>
            <p className="text-lg text-muted-foreground mb-8 max-w-2xl mx-auto">
              We value community feedback! Have a feature request or suggestion?
              Let us know on GitLab.
            </p>
            <div className="flex flex-col sm:flex-row gap-4 justify-center">
              <Link
                href="https://gitlab.com/deepbrain.space/guardy/-/issues"
                target="_blank"
                className="inline-flex items-center gap-2 px-6 py-3 bg-gradient-to-r from-blue-600 to-cyan-600 text-white font-semibold rounded-lg hover:from-blue-700 hover:to-cyan-700 transition-all"
              >
                View Issues
                <ExternalLink className="h-4 w-4" />
              </Link>
              <Link
                href="https://gitlab.com/deepbrain.space/guardy/-/issues/new"
                target="_blank"
                className="inline-flex items-center gap-2 px-6 py-3 border-2 border-border text-foreground font-semibold rounded-lg hover:bg-accent transition-all"
              >
                Suggest a Feature
                <ExternalLink className="h-4 w-4" />
              </Link>
            </div>
          </Card>
        </div>
      </section>

      <Footer />
    </div>
  );
}
