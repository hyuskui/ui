export default function Loading() {
  return (
    <div className="mx-auto flex w-full max-w-3xl flex-col gap-4 py-10">
      <div className="h-9 w-40 animate-pulse rounded-md bg-muted" />
      <div className="h-6 w-80 animate-pulse rounded-md bg-muted" />
      <div className="mt-6 h-[320px] animate-pulse rounded-lg bg-muted" />
    </div>
  );
}
