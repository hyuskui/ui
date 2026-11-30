import { redirect } from "next/navigation";

/** /blocks opens on the Featured tab. */
export default function BlocksIndex() {
  redirect("/blocks/featured");
}
