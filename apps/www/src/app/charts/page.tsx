import { redirect } from "next/navigation";

/** /charts opens on the first tab, as ui.shadcn.com/charts does. */
export default function ChartsIndex() {
  redirect("/charts/area");
}
