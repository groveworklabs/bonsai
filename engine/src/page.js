// Stands in for the collector and the overlay: shows that a page can load a script from the helper server and post back.
{
  const { origin, search } = new URL(document.currentScript.src);
  const tell = (outcome) => {
    document.documentElement.dataset.bonsai = outcome;
  };
  // The page may read only the answer to a post that was accepted, so a refusal arrives as a failure too.
  fetch(`${origin}/post${search}`, {
    method: "POST",
    body: location.href,
  }).then(
    () => tell("posted"),
    () => tell("not-posted"),
  );
}
