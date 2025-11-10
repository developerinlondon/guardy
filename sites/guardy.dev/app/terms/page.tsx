"use client";

import { Header } from "@/components/layout/header";
import { Footer } from "@/components/layout/footer";
import { Card } from "@/components/ui/card";

export default function TermsPage() {
  return (
    <div className="min-h-screen bg-background">
      <Header />

      {/* Hero Section */}
      <section className="relative pt-24 pb-6 px-6">
        <div className="container mx-auto max-w-4xl">
          <h1 className="text-4xl md:text-5xl font-bold mb-4">
            <span className="bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-400 dark:via-cyan-400 dark:to-purple-500 bg-clip-text text-transparent">
              Terms of Service
            </span>
          </h1>
          <p className="text-lg text-muted-foreground">
            Last updated:{" "}
            {new Date().toLocaleDateString("en-US", {
              month: "long",
              day: "numeric",
              year: "numeric",
            })}
          </p>
        </div>
      </section>

      {/* Content */}
      <section className="py-8 px-6">
        <div className="container mx-auto max-w-4xl">
          <Card className="p-8 border-2 bg-slate-50 dark:bg-slate-800">
            <div className="prose prose-slate dark:prose-invert max-w-none">
              <h2>1. Acceptance of Terms</h2>
              <p>
                By downloading, installing, or using Guardy, you agree to be
                bound by these Terms of Service. If you do not agree to these
                terms, do not use the software.
              </p>

              <h2>2. License</h2>
              <p>
                Guardy is open-source software licensed under the MIT License.
                You are free to use, modify, and distribute the software in
                accordance with the terms of the MIT License.
              </p>

              <h2>3. Use of Software</h2>
              <p>
                Guardy is provided as a git hook management and security
                scanning tool. You may use it for:
              </p>
              <ul>
                <li>Managing git hooks in your repositories</li>
                <li>Scanning for secrets and sensitive data</li>
                <li>Enforcing commit message conventions</li>
                <li>Any other lawful purposes consistent with its design</li>
              </ul>

              <h2>4. Disclaimer of Warranties</h2>
              <p>
                THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
                EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
                OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
                NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
                HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY.
              </p>

              <h2>5. Limitation of Liability</h2>
              <p>
                In no event shall DeepBrain Space or the Guardy contributors be
                liable for any direct, indirect, incidental, special, exemplary,
                or consequential damages arising out of the use or inability to
                use the software.
              </p>

              <h2>6. Security Scanning Limitations</h2>
              <p>
                While Guardy includes secret scanning capabilities, it is not a
                guarantee of complete security. Users are responsible for:
              </p>
              <ul>
                <li>Implementing additional security measures</li>
                <li>Regularly reviewing their security practices</li>
                <li>Not relying solely on automated tools for security</li>
              </ul>

              <h2>7. Data Collection</h2>
              <p>
                Guardy runs entirely locally on your machine and does not
                transmit any data to external servers. See our{" "}
                <a
                  href="/privacy"
                  className="text-blue-600 dark:text-cyan-400 hover:underline"
                >
                  Privacy Policy
                </a>{" "}
                for more details.
              </p>

              <h2>8. Modifications to Terms</h2>
              <p>
                We reserve the right to modify these terms at any time.
                Continued use of the software after changes constitutes
                acceptance of the modified terms.
              </p>

              <h2>9. Open Source Compliance</h2>
              <p>
                If you distribute modified versions of Guardy, you must comply
                with the MIT License terms, including attribution requirements.
              </p>

              <h2>10. Contact</h2>
              <p>
                For questions about these terms, please contact us at{" "}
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
