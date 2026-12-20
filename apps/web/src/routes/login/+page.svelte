<script lang="ts">
	import AuthPage from '#lib/components/auth/AuthPage.svelte';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();
</script>

<AuthPage mode="login" {form} challenge={data.challenge} notice={data.notice} />
