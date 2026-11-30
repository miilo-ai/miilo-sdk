/** Provider-neutral metadata in WorkItem.extensions[INTAKE_EXTENSION]. */
export const INTAKE_EXTENSION = "io.miilo.intake" as const;
export const INTAKE_VERSION = 1 as const;
export type IntakeDecision = "pending" | "accepted" | "deferred" | "dismissed";
export type IntakeExecution = "not_started" | "queued" | "running" | "checking" | "ready_for_review" | "completed" | "blocked" | "cancelled";
export type IntakeSynchronization = "not_required" | "pending" | "synchronized" | "failed";
export interface IntakeDetails {
  version: typeof INTAKE_VERSION;
  source: { connectionId: string; externalId: string; revision: string };
  decision: IntakeDecision;
  execution: IntakeExecution;
  synchronization: IntakeSynchronization;
  workflowId: string;
  jobId: string | null;
  deferredUntil: string | null;
}
export const intakeActions = { accept: "intake.accept", defer: "intake.defer", dismiss: "intake.dismiss", handle: "intake.handle", release: "intake.release", handoff: "intake.handoff" } as const;
export const INTAKE_WORK_EXTENSION = "io.miilo.intake.work" as const;
export interface IntakeWorkContext {
  version: 1;
  owner: "unclaimed" | "manual" | "factory";
  sourceStatus: string | null;
  sourceCategory: "unknown" | "not_started" | "in_progress" | "done";
  linksStatus: "available" | "unavailable" | "not_supported";
  links: { url: string; kind: "branch" | "pull_request"; provenance: "source_link" | "owner_confirmed" }[];
}
