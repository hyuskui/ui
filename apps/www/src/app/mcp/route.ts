import { handleMessage, PARSE_ERROR } from "@/lib/mcp";

/**
 * The hyuskui MCP server: `claude mcp add --transport http hyuskui https://ui.hyuskui.com/mcp`.
 * Streamable HTTP without sessions or server-sent events: every tool is a read-only lookup, so a
 * POST gets its answer as plain JSON. The data is public, so any origin may call it.
 */

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "POST, GET, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type, Accept, Authorization, Mcp-Session-Id, Mcp-Protocol-Version, Last-Event-ID",
};

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { ...CORS, "Content-Type": "application/json" } });

export async function POST(request: Request) {
  let message: unknown;
  try {
    message = await request.json();
  } catch {
    return json(PARSE_ERROR, 400);
  }
  // Batches were dropped from MCP in 2025-06-18, but older clients may still send them.
  if (Array.isArray(message)) {
    const replies = message.map(handleMessage).filter((reply) => reply !== null);
    return replies.length ? json(replies) : new Response(null, { status: 202, headers: CORS });
  }
  const reply = handleMessage(message);
  return reply ? json(reply) : new Response(null, { status: 202, headers: CORS });
}

/** No server-initiated messages, so there is no event stream to open. */
export function GET() {
  return new Response("This MCP server takes JSON-RPC over POST. See https://ui.hyuskui.com/docs/mcp", {
    status: 405,
    headers: { ...CORS, Allow: "POST, OPTIONS" },
  });
}

export function OPTIONS() {
  return new Response(null, { status: 204, headers: CORS });
}
