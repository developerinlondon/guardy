"use client";

import { Header } from "@/components/layout/header";
import { Footer } from "@/components/layout/footer";
import { Card } from "@/components/ui/card";

export default function PrivacyPage() {
  return (
    <div className="min-h-screen bg-background">
      <Header />

      {/* Hero Section */}
      <section className="relative pt-24 pb-6 px-6">
        <div className="container mx-auto max-w-4xl">
          <h1 className="text-4xl md:text-5xl font-bold mb-4">
            <span className="bg-gradient-to-r from-blue-600 via-indigo-600 to-purple-600 dark:from-blue-400 dark:via-cyan-400 dark:to-purple-500 bg-clip-text text-transparent">
              Privacy Policy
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
              <h2>Overview</h2>
              <p>
                Guardy is a locally-running, open-source git hook management
                tool. We take your privacy seriously and have designed Guardy to
                respect it completely.
              </p>

              <h2>1. Data Collection</h2>
              <p>
                <strong>
                  Guardy does not collect, transmit, or store any of your data.
                </strong>{" "}
                The software:
              </p>
              <ul>
                <li>Runs entirely on your local machine</li>
                <li>Does not connect to external servers</li>
                <li>Does not send telemetry or analytics</li>
                <li>Does not track usage patterns</li>
                <li>Does not access data outside your git repositories</li>
              </ul>

              <h2>2. Secret Scanning</h2>
              <p>When Guardy scans your code for secrets:</p>
              <ul>
                <li>All scanning happens locally on your machine</li>
                <li>No files or scan results are transmitted anywhere</li>
                <li>Detected secrets remain on your local system</li>
                <li>You have complete control over the scanning process</li>
              </ul>

              <h2>3. Configuration Files</h2>
              <p>
                Guardy creates configuration files (like{" "}
                <code>.guardy.yml</code>) in your repositories. These files:
              </p>
              <ul>
                <li>Are stored locally in your repositories</li>
                <li>Are not transmitted to DeepBrain Space</li>
                <li>Are under your complete control</li>
                <li>May be committed to version control at your discretion</li>
              </ul>

              <h2>4. Website Analytics</h2>
              <p>This website (guardy.dev):</p>
              <ul>
                <li>Does not use cookies for tracking</li>
                <li>Does not use third-party analytics services</li>
                <li>Does not collect personal information</li>
                <li>
                  May log basic server access information (IP addresses,
                  timestamps) for security purposes only
                </li>
              </ul>

              <h2>5. Open Source Transparency</h2>
              <p>Guardy is open-source software. You can:</p>
              <ul>
                <li>
                  Review the complete source code at{" "}
                  <a
                    href="https://gitlab.com/deepbrain.space/guardy"
                    target="_blank"
                    rel="noopener noreferrer"
                    className="text-blue-600 dark:text-cyan-400 hover:underline"
                  >
                    GitLab
                  </a>
                </li>
                <li>Verify that no data is transmitted externally</li>
                <li>Audit the security scanning functionality</li>
                <li>Build from source if desired</li>
              </ul>

              <h2>6. Third-Party Services</h2>
              <p>
                Guardy does not integrate with or transmit data to any
                third-party services. Any git operations (push, pull, etc.) are
                handled by git itself, not by Guardy.
              </p>

              <h2>7. Your Repository Data</h2>
              <p>Guardy operates on your git repositories and may read:</p>
              <ul>
                <li>Staged files (for pre-commit hooks)</li>
                <li>Commit messages (for validation)</li>
                <li>Git configuration (for hook installation)</li>
              </ul>
              <p>
                All of this data remains on your local machine and is never
                transmitted anywhere.
              </p>

              <h2>8. Children's Privacy</h2>
              <p>
                Guardy is a developer tool not directed at children under 13. We
                do not knowingly collect information from children, though the
                local-only nature of the tool means no information is collected
                from anyone.
              </p>

              <h2>9. Changes to This Policy</h2>
              <p>
                We may update this privacy policy from time to time. Any changes
                will be reflected on this page with an updated "Last updated"
                date. Since Guardy operates locally, policy changes do not
                affect the software's operation or data handling.
              </p>

              <h2>10. Contact Us</h2>
              <p>
                If you have questions about this privacy policy, please contact
                us at{" "}
                <a
                  href="mailto:nayeem@deepbrain.space"
                  className="text-blue-600 dark:text-cyan-400 hover:underline"
                >
                  nayeem@deepbrain.space
                </a>
              </p>

              <h2>Summary</h2>
              <p className="text-lg font-semibold">
                Guardy respects your privacy by design. It's a local-only tool
                that doesn't collect, transmit, or store any of your data. Your
                code and your secrets stay on your machine.
              </p>
            </div>
          </Card>
        </div>
      </section>

      <Footer />
    </div>
  );
}
