import { Shield } from "lucide-react";
import Link from "next/link";

export function Footer() {
  return (
    <footer className="relative border-t border-border bg-background/50 backdrop-blur-xl">
      <div className="container mx-auto px-6 py-12">
        <div className="grid grid-cols-5 gap-8 max-w-7xl mx-auto">
          {/* Brand */}
          <div className="space-y-4">
            <div className="flex items-center gap-3">
              <Shield className="h-6 w-6 text-blue-600 dark:text-foreground" />
              <span className="text-lg font-bold text-foreground">Guardy</span>
            </div>
            <p className="text-sm text-muted-foreground">Protect Your Code</p>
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

          {/* Legal */}
          <div className="space-y-4">
            <h3 className="font-semibold text-foreground">Legal</h3>
            <ul className="space-y-2 text-sm">
              <li>
                <Link
                  href="https://gitlab.com/deepbrain.space/guardy/-/blob/main/LICENSE"
                  target="_blank"
                  className="text-muted-foreground hover:text-foreground transition-colors"
                >
                  License
                </Link>
              </li>
              <li>
                <Link
                  href="/terms"
                  className="text-muted-foreground hover:text-foreground transition-colors"
                >
                  Terms of Service
                </Link>
              </li>
              <li>
                <Link
                  href="/privacy"
                  className="text-muted-foreground hover:text-foreground transition-colors"
                >
                  Privacy Policy
                </Link>
              </li>
            </ul>
          </div>
        </div>

        {/* Bottom bar */}
        <div className="mt-12 pt-8 border-t border-border">
          <p className="text-sm text-muted-foreground text-center">
            © {new Date().getFullYear()} DeepBrain Space. MIT License.
          </p>
        </div>
      </div>
    </footer>
  );
}
