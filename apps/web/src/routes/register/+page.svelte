<script lang="ts">
	import AuthPage from '#lib/components/auth/AuthPage.svelte';
	import type { PageProps } from './$types';

	let { form }: PageProps = $props();
</script>

<AuthPage mode="register" {form} />
