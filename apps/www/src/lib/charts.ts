/** One card on the /charts gallery, read from registry/examples/charts/<type>_<variant>.rs. */
export type ChartExample = {
  name: string;
  type: string;
  title: string;
  description: string;
  order: number;
  code: string;
};

/** The gallery's tabs, in shadcn's order. A tab shows only once it has examples. */
export const chartTypes = [
  { slug: "area", title: "Area Charts", label: "Area Chart" },
  { slug: "bar", title: "Bar Charts", label: "Bar Chart" },
  { slug: "line", title: "Line Charts", label: "Line Chart" },
  { slug: "pie", title: "Pie Charts", label: "Pie Chart" },
  { slug: "radar", title: "Radar Charts", label: "Radar Chart" },
  { slug: "radial", title: "Radial Charts", label: "Radial Chart" },
  { slug: "tooltip", title: "Tooltips", label: "Tooltip" },
  { slug: "orderbook", title: "Order Book", label: "Order Book" },
  { slug: "portfolio", title: "Portfolio", label: "Portfolio Chart" },
] as const;

export type ChartType = (typeof chartTypes)[number];
