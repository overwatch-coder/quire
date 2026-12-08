import { bindings, defineConfig, exports } from "cf/config";

export default defineConfig({
	worker: {
		name: "quire-sync-server",
		compatibilityDate: "2026-11-26",
		entrypoint: "src/index.ts",
		observability: {
			enabled: true,
			traces: {
				enabled: true,
			},
		},
		env: {
			ATTACHMENTS: bindings.r2({
				name: "quire-attachments",
			}),
			LIBRARY_DO: bindings.durableObject({
				worker: "quire-sync-server",
				exportName: "LibraryDO",
			}),
		},
		exports: {
			LibraryDO: exports.durableObject({
				storage: "sqlite",
			}),
		},
	},
});
