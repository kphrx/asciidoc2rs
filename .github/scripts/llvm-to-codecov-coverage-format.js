import fs from 'node:fs';

export function readCoverageJson(path) {
  return JSON.parse(fs.readFileSync(path, 'utf8'));
}

export function writeCodecovFormat({path, report, root}) {
  const coverage = convertLlvmCoverageDataToCodecovFormat(report, root);
  fs.writeFileSync(path, JSON.stringify(coverage));
}

function convertLlvmCoverageDataToCodecovFormat(report, root) {
  if (report.type !== 'llvm.coverage.json.export') {
    throw new Error('unknown coverage data format');
  }

  if (report.version.split('.')[0] !== '3') {
    throw new Error('unsupported version');
  }

  const coverage = {};
  for (const data of report.data) {
    for (const func of data.functions) {
      for (const filename of func.filenames) {
        if (!filename.startsWith(root)) continue;
        if (typeof coverage[filename] === "undefined") {
          coverage[filename] = {};
        }

        for (const region of func.regions) {
          const [
            lineStart,
            columnStart,
            lineEnd,
            columnEnd,
            executionCount,
            fileID,
            expandedFileID,
            kind
          ] = region;

          const covered = executionCount > 0;
          for (const line of [...Array(lineEnd - lineStart + 1).keys()].map(i => i + lineStart)) {
            if (typeof coverage[filename][line] === "undefined") {
              coverage[filename][line] = { count: 1, hit: (executionCount > 0 ? 1 : 0) };
              continue;
            }
            coverage[filename][line].count += 1;
            if (executionCount > 0) {
              coverage[filename][line].hit += 1;
            }
          }
        }
      }
    }
  }

  return {
    coverage: Object.fromEntries(Object.entries(coverage).map(([filename, lines]) => {
      return [filename, Object.fromEntries(Object.entries(lines).map(([line, cover]) => {
        if (cover.count === cover.hit) {
          return [line, cover.count];
        }

        if (cover.count === 1) {
          return [line, 0];
        }

        return [line, `${cover.hit}/${cover.count}`];
      }))];
    })),
  };
}
