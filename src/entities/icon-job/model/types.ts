export type IconBuildRequest = {
  sourcePath: string;
  outputDir: string;
  outputName: string;
};

export type IconBuildResult = {
  icnsPath: string;
  iconsetPath: string;
  generatedFiles: number;
};

export type ConversionStatus = "idle" | "ready" | "building" | "success" | "error";
