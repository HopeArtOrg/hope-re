<script lang="ts">
  import { Button } from "$lib/components/ui/button";

  let clicks = $state(0);
</script>

<Button onclick={() => (clicks += 1)}>Apply Ink</Button>
<span data-testid="count">{clicks}</span>
