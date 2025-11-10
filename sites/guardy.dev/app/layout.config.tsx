import { type BaseLayoutProps } from "fumadocs-ui/layouts/shared";
import { Shield, Gitlab } from "lucide-react";
import { ThemeSwitcher } from "@/components/theme-switcher";
import Link from "next/link";

export const baseOptions: BaseLayoutProps = {
  nav: {
    title: (
      <div className="flex items-center gap-3 group">
        <div className="relative">
          <div className="absolute inset-0 bg-gradient-to-r from-blue-600 to-cyan-600 blur-lg opacity-50 group-hover:opacity-75 transition-opacity duration-300" />
          <Shield className="h-7 w-7 text-foreground relative z-10 group-hover:scale-110 transition-transform duration-300" />
        </div>
        <span className="text-xl font-bold text-foreground group-hover:text-blue-600 dark:group-hover:text-cyan-400 transition-colors duration-300">
          Guardy
        </span>
      </div>
    ),
    children: (
      <div className="flex items-center gap-2">
        <Link
          href="https://gitlab.com/deepbrain.space/guardy"
          target="_blank"
          className="text-muted-foreground hover:text-foreground transition-colors"
        >
          <Gitlab className="h-5 w-5" />
        </Link>
        <ThemeSwitcher />
      </div>
    ),
  },
  links: [
    {
      text: "Documentation",
      url: "/docs",
      active: "nested-url",
    },
  ],
};
