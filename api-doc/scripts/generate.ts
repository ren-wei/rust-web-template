/**
 * 从 openapi.json 生成 api-doc 的 TS 接口文件。
 *
 * 用法: node scripts/generate.ts
 * 输入: openapi.json（由 `make generate-openapi` 产出）
 * 输出: src/{tag}.ts（按 OpenAPI tag 分模块）+ src/index.ts
 *
 * 命名规则:
 *   - 类型名 = 后端 schema 名（不做 Input/Output 重命名）
 *   - 函数名 = operationId 转 camelCase
 *   - 响应统一剥壳: XxxApiResponse → data 类型; 分页响应 → PaginatedData<T>
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

// ---------------------------------------------------------------------------
// 配置
// ---------------------------------------------------------------------------
const ROOT = dirname(dirname(fileURLToPath(import.meta.url))); // api-doc/
const INPUT = join(ROOT, "openapi.json");
const SRC = join(ROOT, "src");

/** index.ts 中保留的手写导出（尚未被生成器接管的模块） */
const handwrittenExports = [
    'export * as AuthenticationApi from "./admin/authentication";',
    'export * as EndpointApi from "./admin/endpoint";',
    'export * as LoginLogApi from "./admin/login-log";',
    'export * as MenuApi from "./admin/menu";',
    'export * as OperationLogApi from "./admin/operation-log";',
    'export * as OrganizationApi from "./admin/organization";',
    'export * as SystemLogApi from "./admin/system-log";',
    "",
    "// 导出 axios 实例，供外部添加拦截器",
    'export { axiosInstance } from "./base";',
    "",
];

function exportedNamespace(line: string): string | undefined {
    return line.match(/^export \* as ([A-Za-z0-9_]+) from /)?.[1];
}

function exportedTypeNames(line: string): string[] {
    const match = line.match(/^export type \{ (.+) \} from /);
    if (!match) return [];
    return match[1].split(",").map((name) => name.trim().split(/\s+as\s+/).pop()!);
}

function generatedIndexExports(generatedExports: string[]): string[] {
    const generatedNamespaces = new Set(generatedExports.map(exportedNamespace).filter(Boolean));
    const generatedPaths = new Set(
        generatedExports
            .map((line) => line.match(/ from "(.+)";$/)?.[1])
            .filter((path): path is string => Boolean(path)),
    );

    const lines = handwrittenExports.filter((line) => {
        const namespace = exportedNamespace(line);
        if (namespace && generatedNamespaces.has(namespace)) return false;

        const typeNames = exportedTypeNames(line);
        if (typeNames.length > 0) {
            const path = line.match(/ from "(.+)";$/)?.[1];
            if (path && generatedPaths.has(path)) return false;
        }

        return true;
    });

    if (generatedExports.length > 0) {
        lines.push("", "// 以下由 scripts/generate.ts 自动生成");
        lines.push(...generatedExports);
    }

    return lines;
}

// ---------------------------------------------------------------------------
// 工具
// ---------------------------------------------------------------------------
function camelCase(s: string): string {
    const parts = s.split("_");
    return parts[0] + parts.slice(1).map((p) => p.charAt(0).toUpperCase() + p.slice(1)).join("");
}

function pascalCase(s: string): string {
    const c = camelCase(s);
    return c.charAt(0).toUpperCase() + c.slice(1);
}

/** tag "app/upload" → "AppUploadApi"; "app/download-link" → "AppDownloadLinkApi" */
/** tag "admin/customer" → "CustomerApi"（与手写的 admin 模块命名保持一致） */
function namespaceName(tag: string): string {
    const namePart = tag.startsWith("admin/") ? tag.slice("admin/".length) : tag;
    return namePart
        .split(/[/-]/)
        .map((p) => p.charAt(0).toUpperCase() + p.slice(1))
        .join("") + "Api";
}

/** schema $ref → 组件名；去掉后端枚举包装的 Schema 后缀 */
function refName(ref: string): string {
    const name = ref.split("/").pop()!;
    return name.endsWith("Schema") ? name.slice(0, -"Schema".length) : name;
}

/** 按展示名查找 schema（兼容被剥掉 Schema 后缀的枚举包装类型） */
function resolveSchema(name: string, schemas: Record<string, Schema>): Schema | undefined {
    return schemas[name] ?? schemas[`${name}Schema`];
}

const REQUEST_METHODS: Record<string, string> = {
    get: "requestGet",
    post: "requestPost",
    put: "requestPut",
    delete: "requestDelete",
};

// ---------------------------------------------------------------------------
// schema → TS 类型
// ---------------------------------------------------------------------------
type Schema = any;

function tsType(schema: Schema, schemas: Record<string, Schema>): string {
    if (schema.$ref) return refName(schema.$ref);
    const variants = schema.oneOf ?? schema.anyOf;
    if (Array.isArray(variants)) {
        const nonNull = variants.filter((item: Schema) => item.type !== "null");
        const nullable = nonNull.length !== variants.length;
        const union = nonNull.map((item: Schema) => tsType(item, schemas)).join(" | ") || "unknown";
        return nullable ? `${union} | null` : union;
    }
    const t = schema.type;
    if (Array.isArray(t)) {
        const base = t.filter((x) => x !== "null")[0] ?? "unknown";
        return `${tsType({ ...schema, type: base }, schemas)} | null`;
    }
    switch (t) {
        case "string":
            if (schema.enum) return `"${schema.enum.join('" | "')}"`;
            return "string";
        case "integer":
        case "number":
            return "number";
        case "boolean":
            return "boolean";
        case "array":
            return `${tsType(schema.items ?? {}, schemas)}[]`;
        case "object": {
            if (schema.additionalProperties) {
                return `Record<string, ${tsType(schema.additionalProperties, schemas)}>`;
            }
            return "object";
        }
        default:
            return "unknown";
    }
}

/** 枚举 schema（string + enum）→ TS enum 文本 */
function tsEnum(name: string, schema: Schema): string {
    const lines = [`export enum ${name} {`];
    for (const value of schema.enum ?? []) {
        const variant = value
            .split(/[_-]/)
            .map((p) => p.charAt(0).toUpperCase() + p.slice(1))
            .join("");
        lines.push(`    ${variant} = "${value}",`);
    }
    lines.push("}");
    return lines.join("\n");
}

function isEnumSchema(schema: Schema): boolean {
    return schema.type === "string" && Array.isArray(schema.enum) && schema.enum.length > 0;
}

/** 展平 allOf：合并各成员的字段（$ref 成员递归解析），用于 serde flatten 生成的组合 schema */
function schemaProperties(schema: Schema, schemas: Record<string, Schema>): Record<string, Schema> {
    const props: Record<string, Schema> = { ...(schema.properties ?? {}) };
    for (const member of schema.allOf ?? []) {
        const resolved = member.$ref ? resolveSchema(refName(member.$ref), schemas) : member;
        if (!resolved) continue;
        Object.assign(props, schemaProperties(resolved, schemas));
    }
    return props;
}

/** 展平 allOf：合并各成员的 required */
function schemaRequired(schema: Schema, schemas: Record<string, Schema>): Set<string> {
    const required = new Set<string>(schema.required ?? []);
    for (const member of schema.allOf ?? []) {
        const resolved = member.$ref ? resolveSchema(refName(member.$ref), schemas) : member;
        if (!resolved) continue;
        for (const name of schemaRequired(resolved, schemas)) required.add(name);
    }
    return required;
}

/** object schema → TS interface 文本 */
function tsInterface(name: string, schema: Schema, schemas: Record<string, Schema>): string {
    const required = schemaRequired(schema, schemas);
    const lines: string[] = [];
    for (const [prop, ps] of Object.entries<any>(schemaProperties(schema, schemas))) {
        if (ps.description) {
            lines.push(`    /** ${ps.description} */`);
        }
        const opt = required.has(prop) ? "" : "?";
        lines.push(`    ${prop}${opt}: ${tsType(ps, schemas)};`);
    }
    return `export interface ${name} {\n${lines.join("\n")}\n}`;
}

// ---------------------------------------------------------------------------
// 响应剥壳
// ---------------------------------------------------------------------------
/** 文件下载类响应：客户端必须跳过 JSON 解包，直接按 Blob 处理 */
function binaryContentType(op: any): string | undefined {
    const resp = op.responses?.["200"] ?? op.responses?.["2XX"];
    const content = resp?.content ?? {};
    if (content["application/json"]) return undefined;
    return Object.keys(content).find(
        (type) =>
            type.startsWith("text/") ||
            type.includes("application/octet-stream") ||
            type.includes("application/pdf") ||
            type.includes("application/zip") ||
            type.includes("spreadsheetml"),
    );
}

function unwrapReturnType(op: any, schemas: Record<string, Schema>): string {
    const resp = op.responses?.["200"] ?? op.responses?.["2XX"];
    if (!resp?.content) return "void";
    const schema =
        resp.content["application/json"]?.schema ??
        resp.content["*/*"]?.schema ??
        resp.content["application/octet-stream"]?.schema;
    if (!schema) return "void";
    if (schema.$ref) {
        const name = refName(schema.$ref);
        const s = schemas[name];
        if (name.endsWith("ApiResponse")) {
            return unwrapData(s.properties.data, schemas);
        }
        return unwrapData(schema, schemas);
    }
    return tsType(schema, schemas);
}

function unwrapData(dataSchema: Schema, schemas: Record<string, Schema>): string {
    if (dataSchema.$ref) {
        const name = refName(dataSchema.$ref);
        const s = schemas[name] ?? {};
        const props = s.properties ?? {};
        if (props.records && props.current && props.size && props.total) {
            return `PaginatedData<${tsType(props.records.items ?? {}, schemas)}>`;
        }
        return name;
    }
    return tsType(dataSchema, schemas);
}

// ---------------------------------------------------------------------------
// 操作解析
// ---------------------------------------------------------------------------
interface Operation {
    path: string;
    method: string;
    op: any;
    tag: string;
}

function collectOperations(spec: any): Operation[] {
    const ops: Operation[] = [];
    for (const [path, methods] of Object.entries<any>(spec.paths ?? {})) {
        for (const [method, op] of Object.entries<any>(methods)) {
            if (!REQUEST_METHODS[method]) continue;
            ops.push({ path, method, op, tag: op.tags?.[0] ?? "default" });
        }
    }
    return ops;
}

function buildUrlTemplate(path: string, pathParams: any[]): string {
    let url = path;
    for (const p of pathParams) {
        url = url.replace(`{${p.name}}`, `\${encodeURIComponent(${p.name})}`);
    }
    return url;
}

function isOptionalParam(p: any): boolean {
    if (!p.required) return true;
    const schema = p.schema ?? {};
    if (schema.nullable) return true;
    if (Array.isArray(schema.type) && schema.type.includes("null")) return true;
    if (Array.isArray(schema.oneOf) && schema.oneOf.some((item: any) => item.type === "null")) {
        return true;
    }
    return false;
}

function parameterFieldLines(params: any[], schemas: Record<string, Schema>): string[] {
    return params.map((p: any) => {
        const description = p.description ? `/** ${p.description} */\n    ` : "";
        const opt = isOptionalParam(p) ? "?" : "";
        return `    ${description}${p.name}${opt}: ${tsType(p.schema ?? { type: "string" }, schemas)};`;
    });
}

function sameFields(
    params: any[],
    schema: Schema | undefined,
    schemas: Record<string, Schema>,
): boolean {
    const schemaFields = Object.keys(schema ? schemaProperties(schema, schemas) : {}).sort();
    const paramFields = params.map((p: any) => p.name).sort();
    return (
        schemaFields.length === paramFields.length &&
        schemaFields.every((field, index) => field === paramFields[index])
    );
}

function queryParamTypeName(
    fnName: string,
    queryParams: any[],
    schemas: Record<string, Schema>,
): { name: string; code?: string } {
    const requestName = `${pascalCase(fnName)}Request`;
    if (sameFields(queryParams, resolveSchema(requestName, schemas), schemas)) {
        return { name: requestName };
    }

    const paramsName = `${pascalCase(fnName)}Params`;
    const fields = parameterFieldLines(queryParams, schemas);
    return {
        name: paramsName,
        code: `export interface ${paramsName} {\n${fields.join("\n")}\n}`,
    };
}

function generateFunction(
    path: string,
    method: string,
    op: any,
    schemas: Record<string, Schema>,
): { code: string; queryTypeCode?: string; usedMethods: Set<string>; usedTypes: Set<string> } {
    const fnName = camelCase(op.operationId ?? `${method}_${path}`);
    const pathParams = (op.parameters ?? []).filter((p: any) => p.in === "path" && path.includes(`{${p.name}}`));
    const queryParams = (op.parameters ?? []).filter((p: any) => p.in === "query" || (p.in === "path" && !path.includes(`{${p.name}}`)));
    const bodySchema = op.requestBody?.content?.["application/json"]?.schema;

    const args: string[] = [];
    const callArgs: string[] = [];
    const usedTypes = new Set<string>();

    for (const p of pathParams) {
        args.push(`${p.name}: ${tsType(p.schema ?? { type: "string" }, schemas)}`);
    }
    let queryTypeCode: string | undefined;
    if (queryParams.length > 0) {
        const queryType = queryParamTypeName(fnName, queryParams, schemas);
        queryTypeCode = queryType.code;
        args.push(`params: ${queryType.name}`);
        callArgs.push("params");
        usedTypes.add(queryType.name);
    }
    if (bodySchema) {
        const bodyType = bodySchema.$ref ? refName(bodySchema.$ref) : tsType(bodySchema, schemas);
        args.push(`body: ${bodyType}`);
        callArgs.push("body");
        usedTypes.add(bodyType);
    }

    const binaryType = binaryContentType(op);
    const returnType = binaryType ? "Blob" : unwrapReturnType(op, schemas);
    const url = buildUrlTemplate(path, pathParams);
    const requestFn = REQUEST_METHODS[method];
    const usedMethods = new Set([binaryType ? "axiosInstance" : requestFn]);

    const docs: string[] = [];
    if (op.summary) docs.push(op.summary);
    if (op.description && op.description !== op.summary) {
        docs.push(op.description);
    }

    const lines: string[] = [];
    if (docs.length > 0) {
        lines.push("/**");
        for (const d of docs) lines.push(` * ${d}`);
        lines.push(" */");
    }
    const argStr = args.join(", ");
    lines.push(`export function ${fnName}(${argStr}): Promise<${returnType}> {`);

    if (binaryType) {
        const config = queryParams.length > 0 ? 'params, responseType: "blob"' : 'responseType: "blob"';
        const bodyArg = bodySchema ? "body, " : "undefined, ";
        switch (method) {
            case "get":
                lines.push(
                    `    return axiosInstance.get(\`${url}\`, { ${config} }) as unknown as Promise<Blob>;`,
                );
                break;
            case "post":
                lines.push(
                    `    return axiosInstance.post(\`${url}\`, ${bodyArg}{ ${config} }) as unknown as Promise<Blob>;`,
                );
                break;
            case "put":
                lines.push(
                    `    return axiosInstance.put(\`${url}\`, ${bodyArg}{ ${config} }) as unknown as Promise<Blob>;`,
                );
                break;
            case "delete":
                lines.push(
                    `    return axiosInstance.delete(\`${url}\`, { ${config} }) as unknown as Promise<Blob>;`,
                );
                break;
        }
    } else {
        const callStr = callArgs.length > 0 ? `, ${callArgs.join(", ")}` : "";
        lines.push(`    return ${requestFn}(\`${url}\`${callStr});`);
    }
    lines.push("}");
    return { code: lines.join("\n"), queryTypeCode, usedMethods, usedTypes };
}

// ---------------------------------------------------------------------------
// 模块生成
// ---------------------------------------------------------------------------
function generateModule(tag: string, ops: Operation[], schemas: Record<string, Schema>): string {
    const fns = ops.map(({ path, method, op }) => generateFunction(path, method, op, schemas));

    // 收集用到的 schema 名（函数参数/返回值中的类型）
    const used = new Set<string>();
    const methodSet = new Set<string>();
    for (const fn of fns) {
        fn.usedTypes.forEach((t) => used.add(t));
        fn.usedMethods.forEach((m) => methodSet.add(m));
        const m = fn.code.match(/Promise<PaginatedData<([A-Za-z0-9_]+)>>/);
        if (m) used.add(m[1]);
        // 从返回值与查询参数类型里提取引用类型（查询接口中的枚举也要落盘）
        const scanned = `${fn.code}\n${fn.queryTypeCode ?? ""}`;
        for (const t of scanned.matchAll(/\b[A-Z][A-Za-z0-9_]*\b/g)) {
            if (schemas[t[0]]) used.add(t[0]);
        }
    }

    // 依赖收集（$ref 递归）
    const allTypes = new Set<string>();
    const visit = (name: string) => {
        if (allTypes.has(name)) return;
        const s = resolveSchema(name, schemas);
        if (!s) return;
        allTypes.add(name);
        const walk = (x: Schema) => {
            if (!x || typeof x !== "object") return;
            if (x.$ref) {
                visit(refName(x.$ref));
                return;
            }
            if (Array.isArray(x)) {
                x.forEach(walk);
                return;
            }
            for (const v of Object.values(x)) {
                if (v && typeof v === "object") walk(v);
            }
        };
        walk(s.properties ?? {});
        if (s.items) walk(s.items);
    };
    used.forEach(visit);

    const header = `// 本文件由 scripts/generate.ts 从 openapi.json 自动生成，请勿手改`;
    const imports = [...methodSet].sort().join(", ");
    const lines = [header, "", `import { ${imports} } from "../base";`, ""];

    const emittedQueryTypes = new Set<string>();
    for (const fn of fns) {
        if (!fn.queryTypeCode) continue;
        const name = fn.queryTypeCode.match(/^export interface ([A-Za-z0-9_]+)/)?.[1];
        if (name && emittedQueryTypes.has(name)) continue;
        if (name) emittedQueryTypes.add(name);
        lines.push(fn.queryTypeCode, "");
    }

    for (const fn of fns) {
        lines.push(fn.code, "");
    }

    // 类型（先枚举后接口，按依赖顺序）
    const emitted = new Set<string>();
    const emit = (name: string) => {
        if (emitted.has(name)) return;
        emitted.add(name);
        const s = resolveSchema(name, schemas)!;
        if (isEnumSchema(s)) {
            lines.push(tsEnum(name, s), "");
        } else {
            // 递归先输出依赖
            const emitDependencies = (x: Schema) => {
                if (!x || typeof x !== "object") return;
                if (x.$ref) {
                    emit(refName(x.$ref));
                    return;
                }
                if (Array.isArray(x)) {
                    x.forEach(emitDependencies);
                    return;
                }
                Object.values(x).forEach(emitDependencies);
            };
            emitDependencies({ properties: s.properties ?? {}, allOf: s.allOf, items: s.items });
            if (s.description) {
                lines.push(`/** ${s.description} */`);
            }
            lines.push(tsInterface(name, s, schemas), "");
        }
    };
    allTypes.forEach((name) => emit(name));

    if (fns.some((fn) => fn.code.includes("PaginatedData<"))) {
        lines.push(
            "/** 分页数据 */",
            "export interface PaginatedData<T> {",
            "    current: number;",
            "    size: number;",
            "    total: number;",
            "    records: T[];",
            "}",
            "",
        );
    }

    return lines.join("\n");
}

// ---------------------------------------------------------------------------
// 入口
// ---------------------------------------------------------------------------
function main() {
    const spec = JSON.parse(readFileSync(INPUT, "utf8"));
    const schemas = spec.components?.schemas ?? {};

    const ops = collectOperations(spec);
    const byTag = new Map<string, Operation[]>();
    for (const op of ops) {
        if (!byTag.has(op.tag)) byTag.set(op.tag, []);
        byTag.get(op.tag)!.push(op);
    }

    const generatedExports: string[] = [];
    for (const [tag, tagOps] of byTag) {
        const relPath = `./${tag}`;
        const filePath = join(SRC, `${tag}.ts`);
        mkdirSync(dirname(filePath), { recursive: true });
        writeFileSync(filePath, generateModule(tag, tagOps, schemas));
        generatedExports.push(`export * as ${namespaceName(tag)} from "${relPath}";`);
        console.log(`generated ${filePath}`);
    }

    const indexLines = generatedIndexExports(generatedExports);
    writeFileSync(join(SRC, "index.ts"), indexLines.join("\n") + "\n");
    console.log(`generated ${join(SRC, "index.ts")}`);
}

main();
