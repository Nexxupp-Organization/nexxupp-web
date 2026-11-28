import CortexModeToggle from "./CortexModeToggle";

export default function CortexView({ active }: { active: number }) {
  return (
    <main>
      {/* Cortex UI — coming soon. Built out one section at a time. */}
      <div className="flex justify-center pt-24">
        <CortexModeToggle active={active} />
      </div>
    </main>
  );
}
