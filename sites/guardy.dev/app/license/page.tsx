"use client";

import { Header } from "@/components/layout/header";
import { Footer } from "@/components/layout/footer";
import { Card } from "@/components/ui/card";

export default function LicensePage() {
  return (
    <div className="min-h-screen bg-background">
      <Header />

      {/* Hero Section */}
      <section className="relative pt-24 pb-6 px-6">
        <div className="container mx-auto max-w-4xl">
          <h1 className="text-4xl md:text-5xl font-bold mb-4">
            <span className="bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-400 dark:via-cyan-400 dark:to-purple-500 bg-clip-text text-transparent">
              MIT License
            </span>
          </h1>
          <p className="text-lg text-muted-foreground">
            Guardy is free and open-source software
          </p>
        </div>
      </section>

      {/* Content */}
      <section className="py-8 px-6">
        <div className="container mx-auto max-w-4xl">
          <Card className="p-8 border-2 bg-slate-50 dark:bg-slate-800">
            <div className="prose prose-slate dark:prose-invert max-w-none">
              <h2>MIT License</h2>
              <p>Copyright (c) 2025 DeepBrain Space</p>

              <p>
                Permission is hereby granted, free of charge, to any person
                obtaining a copy of this software and associated documentation
                files (the "Software"), to deal in the Software without
                restriction, including without limitation the rights to use,
                copy, modify, merge, publish, distribute, sublicense, and/or
                sell copies of the Software, and to permit persons to whom the
                Software is furnished to do so, subject to the following
                conditions:
              </p>

              <p>
                The above copyright notice and this permission notice shall be
                included in all copies or substantial portions of the Software.
              </p>

              <p className="uppercase font-semibold">
                THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
                EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
                OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
                NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
                HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
                WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
                FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
                OTHER DEALINGS IN THE SOFTWARE.
              </p>

              <hr className="my-8" />

              <h2>What This Means For You</h2>

              <h3>✅ You Can:</h3>
              <ul>
                <li>
                  <strong>Use</strong> Guardy commercially or personally
                </li>
                <li>
                  <strong>Modify</strong> the source code for your needs
                </li>
                <li>
                  <strong>Distribute</strong> original or modified versions
                </li>
                <li>
                  <strong>Sublicense</strong> the software
                </li>
                <li>
                  <strong>Use privately</strong> without publishing changes
                </li>
              </ul>

              <h3>📋 You Must:</h3>
              <ul>
                <li>
                  <strong>Include the license</strong> in any distribution
                </li>
                <li>
                  <strong>Include the copyright notice</strong> in copies
                </li>
              </ul>

              <h3>🚫 Limitations:</h3>
              <ul>
                <li>
                  <strong>No warranty</strong> - software provided "as is"
                </li>
                <li>
                  <strong>No liability</strong> - authors not liable for damages
                </li>
                <li>
                  <strong>No trademark</strong> rights granted
                </li>
              </ul>

              <hr className="my-8" />

              <h2>Source Code</h2>
              <p>
                The complete source code for Guardy is available on{" "}
                <a
                  href="https://gitlab.com/deepbrain.space/guardy"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-blue-600 dark:text-cyan-400 hover:underline"
                >
                  GitLab
                </a>
                .
              </p>

              <h2>Contributing</h2>
              <p>
                We welcome contributions! By contributing to Guardy, you agree
                that your contributions will be licensed under the same MIT
                License.
              </p>

              <h2>Questions?</h2>
              <p>
                For questions about licensing, please contact us at{" "}
                <a
                  href="mailto:nayeem@deepbrain.space"
                  className="text-blue-600 dark:text-cyan-400 hover:underline"
                >
                  nayeem@deepbrain.space
                </a>
              </p>
            </div>
          </Card>
        </div>
      </section>

      <Footer />
    </div>
  );
}
