/** Shown while a chart tab streams in; also the Suspense boundary that lets `params` be read. */
export default function Loading() {
  return (
    <div className="mx-auto flex w-full max-w-[1400px] flex-col items-center gap-4 px-4 pt-24 md:px-8">
      <div className="h-12 w-[28rem] max-w-full animate-pulse rounded-md bg-muted" />
      <div className="h-6 w-96 max-w-full animate-pulse rounded-md bg-muted" />
      <div className="mt-16 h-[500px] w-full animate-pulse rounded-xl bg-muted" />
    </div>
  );
}
