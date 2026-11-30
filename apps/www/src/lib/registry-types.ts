export type RegistryFile = { path: string; content: string };

export type RegistryItem = {
  name: string;
  type: "registry:ui" | "registry:lib";
  title: string;
  description: string;
  dependencies: string[];
  files: RegistryFile[];
  example?: string | null;
};
