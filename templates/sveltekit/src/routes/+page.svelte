<script lang="ts">
  import { greeting } from "#lib/greeting.ts";
</script>

<svelte:head>
  <title>{{display_name_html}}</title>
</svelte:head>

<main>
  <h1>{{display_name_html}}</h1>
  <p>{greeting("visitor")}</p>
</main>
