import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

const gapTarget = 'http://127.0.0.1:4173';

export default defineConfig({
	plugins: [sveltekit()],
	server: {
		proxy: {
			'/graphql': gapTarget,
			'/ag-ui': gapTarget,
			'/mcp': gapTarget,
			'/a2a': gapTarget,
			'/.well-known': gapTarget,
			'/healthz': gapTarget,
			'/readyz': gapTarget,
			'/metrics': gapTarget
		}
	},
	build: {
		target: 'esnext'
	}
});
