import { describe, expect, it } from "vitest";

import { downloadName, fileStem, jsonText } from "../../src/model/download";

describe("fileStem", () => {
  it("drops the extension of a model", () => {
    expect(fileStem("immigration_death.xml")).toBe("immigration_death");
    expect(fileStem("model.SBML")).toBe("model");
  });

  it("keeps letters, digits, dots and dashes only", () => {
    expect(fileStem("my model (v2).xml")).toBe("my_model_v2");
    expect(fileStem("../../etc/passwd")).toBe("etc_passwd");
    expect(fileStem("BIOMD0000000001.v1.xml")).toBe("BIOMD0000000001.v1");
  });

  it("has a name for a file without one", () => {
    expect(fileStem(".xml")).toBe("model");
    expect(fileStem("")).toBe("model");
  });
});

describe("downloadName", () => {
  it("names every download after its model", () => {
    expect(downloadName("seir.xml", "report")).toBe("seir.efect_report.json");
    expect(downloadName("seir", "tests")).toBe("seir.efect_tests.json");
    expect(downloadName("seir", "sample")).toBe("seir.sample.csv");
    expect(downloadName("seir", "comparison")).toBe("seir.efect_comparison.json");
  });

  it("names the report and the comparison after their test", () => {
    expect(downloadName("seir", "report", "efect")).toBe("seir.efect_report.json");
    expect(downloadName("seir", "report", "ks")).toBe("seir.ks_report.json");
    expect(downloadName("seir", "comparison", "joint")).toBe("seir.joint_comparison.json");
    expect(downloadName("seir", "sample", "joint")).toBe("seir.sample.csv");
  });
});

describe("jsonText", () => {
  it("ends with a newline and reads back", () => {
    const text = jsonText({ sampleSize: 5 });
    expect(text.endsWith("}\n")).toBe(true);
    expect(JSON.parse(text)).toEqual({ sampleSize: 5 });
  });
});
