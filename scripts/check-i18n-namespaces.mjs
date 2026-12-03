// Fails when code reachable from a page uses a translation key whose namespace may not be loaded yet.
//
// Dictionaries are split into namespaces (resources/js/i18n/id/*.ts). `common`, `server` and `validation` are always
// loaded; every other namespace registers itself when a module under resources/js/i18n/namespaces/ is evaluated.
// For each page the script follows imports and applies two rules:
//
//   - code in the page's eager graph (static imports) may use a key only if a namespace module sits in that same
//     static graph;
//   - code that is only reachable through a dynamic import() runs later, so it may also use what the importing graph
//     registered, plus the namespace modules in the dynamic chunk's own static graph.
//
// It also fails when a key is defined in two namespaces, or when the id and en dictionaries disagree. Keys are matched
// as string literals (single, double or template without substitutions) against the real dictionary keys, found with
// the TypeScript compiler; a key built at runtime (a template literal with a substitution) is only a warning.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../resources/js');
const core = new Set(['common', 'server', 'validation']);
const problems = [];

function parse(file) {
    return ts.createSourceFile(file, readFileSync(file, 'utf8'), ts.ScriptTarget.ESNext, true, ts.ScriptKind.TSX);
}

function propertyName(name) {
    return ts.isIdentifier(name) || ts.isStringLiteralLike(name) ? name.text : null;
}

/** The keys of the object literal a dictionary module exports. */
function dictionaryKeys(file) {
    const keys = [];

    function visit(node) {
        if (ts.isObjectLiteralExpression(node) && node.parent && !ts.isObjectLiteralExpression(node.parent)) {
            for (const property of node.properties) {
                const name = property.name ? propertyName(property.name) : null;

                if (name !== null) {
                    keys.push(name);
                }
            }
        } else {
            ts.forEachChild(node, visit);
        }
    }

    visit(parse(file));

    return keys;
}

const namespaces = readdirSync(join(root, 'i18n/id')).map((file) => file.replace(/\.ts$/, ''));
const keyNamespace = new Map();

for (const namespace of namespaces) {
    const ids = dictionaryKeys(join(root, 'i18n/id', `${namespace}.ts`));

    for (const key of ids) {
        const existing = keyNamespace.get(key);

        if (existing !== undefined) {
            problems.push(`key "${key}" is defined in both "${existing}" and "${namespace}"`);
        }

        keyNamespace.set(key, namespace);
    }

    const english = new Set(dictionaryKeys(join(root, 'i18n/en', `${namespace}.ts`)));
    const missing = ids.filter((key) => !english.has(key));
    const extra = [...english].filter((key) => !ids.includes(key));

    if (missing.length > 0 || extra.length > 0) {
        problems.push(
            `en/${namespace}.ts differs from id/${namespace}.ts (missing: ${missing.join(', ')}; extra: ${extra.join(', ')})`,
        );
    }

    if (!core.has(namespace) && !existsSync(join(root, 'i18n/namespaces', `${namespace}.ts`))) {
        problems.push(`namespace "${namespace}" has a dictionary but no module in i18n/namespaces/`);
    }
}

function walk(directory) {
    return readdirSync(directory, { withFileTypes: true }).flatMap((entry) =>
        entry.isDirectory() ? walk(join(directory, entry.name)) : [join(directory, entry.name)],
    );
}

function resolveImport(from, specifier) {
    let base;

    if (specifier.startsWith('@/')) {
        base = join(root, specifier.slice(2));
    } else if (specifier.startsWith('.')) {
        base = resolve(dirname(from), specifier);
    } else {
        return null;
    }

    const candidates = [`${base}.ts`, `${base}.tsx`, join(base, 'index.ts'), join(base, 'index.tsx'), base];

    return candidates.find((candidate) => existsSync(candidate) && statSync(candidate).isFile()) ?? null;
}

const modules = new Map();

for (const file of walk(root).filter((name) => /\.tsx?$/.test(name))) {
    const staticImports = [];
    const dynamicImports = [];
    const keys = new Set();
    const prefixes = [];

    function visit(node) {
        const specifier =
            (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) && node.moduleSpecifier
                ? node.moduleSpecifier.text
                : null;

        if (specifier !== null) {
            staticImports.push(resolveImport(file, specifier));
        } else if (
            ts.isCallExpression(node) &&
            node.expression.kind === ts.SyntaxKind.ImportKeyword &&
            node.arguments[0] &&
            ts.isStringLiteralLike(node.arguments[0])
        ) {
            dynamicImports.push(resolveImport(file, node.arguments[0].text));
        } else if (ts.isStringLiteralLike(node) && keyNamespace.has(node.text) && !file.includes('/i18n/')) {
            keys.add(node.text);
        } else if (ts.isTemplateExpression(node) && /^[A-Za-z_][\w.-]*\.$/.test(node.head.text)) {
            prefixes.push(node.head.text);
        }

        ts.forEachChild(node, visit);
    }

    visit(parse(file));
    modules.set(file, {
        staticImports: staticImports.filter(Boolean),
        dynamicImports: dynamicImports.filter(Boolean),
        keys,
        prefixes,
    });
}

/** Every module reachable from `entry` through static imports only. */
function staticGraph(entry) {
    const seen = new Set();
    const queue = [entry];

    while (queue.length > 0) {
        const file = queue.pop();

        if (!seen.has(file)) {
            seen.add(file);
            queue.push(...(modules.get(file)?.staticImports ?? []));
        }
    }

    return seen;
}

function registered(graph) {
    const names = new Set();

    for (const file of graph) {
        const name = file.match(/i18n\/namespaces\/([\w-]+)\.ts$/)?.[1];

        if (name) {
            names.add(name);
        }
    }

    return names;
}

const pagesDirectory = join(root, 'pages');
const pages = [...modules.keys()].filter((file) => file.startsWith(pagesDirectory));

for (const page of pages) {
    const label = relative(pagesDirectory, page);
    const checked = new Set();
    const units = [{ entry: page, inherited: new Set(core) }];
    const visitedEntries = new Set();

    while (units.length > 0) {
        const { entry, inherited } = units.shift();

        if (visitedEntries.has(entry)) {
            continue;
        }

        visitedEntries.add(entry);

        const graph = staticGraph(entry);
        const loaded = new Set([...inherited, ...registered(graph)]);

        for (const file of graph) {
            const { keys, prefixes, dynamicImports } = modules.get(file);

            if (!checked.has(file)) {
                checked.add(file);

                for (const key of keys) {
                    const namespace = keyNamespace.get(key);

                    if (!loaded.has(namespace)) {
                        problems.push(
                            `${label}: "${key}" (namespace "${namespace}") is used in ${relative(root, file)}, which can run before that namespace is imported`,
                        );
                    }
                }

                for (const prefix of prefixes) {
                    console.warn(`warning: ${relative(root, file)} builds keys from "${prefix}"; check them by hand`);
                }
            }

            for (const target of dynamicImports) {
                units.push({ entry: target, inherited: loaded });
            }
        }
    }
}

if (problems.length > 0) {
    const unique = [...new Set(problems)];

    console.error(unique.join('\n'));
    console.error(`\ni18n namespace check failed (${unique.length} problem(s)).`);
    process.exit(1);
}

console.log(`i18n namespace check passed for ${pages.length} pages.`);
