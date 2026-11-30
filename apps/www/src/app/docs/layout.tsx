import { DocsSidebar } from "@/components/docs-sidebar";

// Measured from ui.shadcn.com/docs at 1440px: a 288px sidebar, a 640px content column
// centered between it and a 272px "On This Page" column (rendered by DocsPage).
export default function DocsLayout({ children }: LayoutProps<"/docs">) {
  return (
    <div className="flex w-full">
      <aside className="sticky top-16 hidden h-[calc(100vh-4rem)] w-72 flex-none overflow-y-auto border-r py-8 pr-4 pl-[26px] md:block">
        <DocsSidebar />
      </aside>
      <main className="min-w-0 flex-1">{children}</main>
    </div>
  );
}
