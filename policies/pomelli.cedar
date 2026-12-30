// Pomelli Open — Deterministic Cedar Authorization Policy (GAP v2.2.0, INV-04)
// Compiled against gap_sec::authz::DEFAULT_CEDAR_SCHEMA.

@id("pomelli-standard-forbid-cross-tenant")
forbid (
    principal,
    action,
    resource
) when {
    principal.tenant != resource.tenant
        && !(principal.scopes.contains("admin:impersonate"))
};

@id("pomelli-standard-forbid-t2-mutate")
forbid (
    principal,
    action == Action::"Mutate",
    resource
) when {
    resource has trust && resource.trust == "T2"
};

@id("pomelli-standard-forbid-irreversible-unapproved")
forbid (
    principal,
    action == Action::"Mutate",
    resource
) when {
    resource has sideEffect
        && (resource.sideEffect == "IRREVERSIBLE" || resource.sideEffect == "UNKNOWN")
        && !(context.approved && context.approverIsDifferent)
};

@id("pomelli-standard-forbid-tainted-mutate")
forbid (
    principal,
    action == Action::"Mutate",
    resource
) when {
    context.taintedDataflow
        && !(context.approved && context.approverIsDifferent)
};

@id("pomelli-standard-permit-tenant")
permit (
    principal,
    action in [
        Action::"Discover",
        Action::"Execute",
        Action::"Traverse",
        Action::"Mutate",
        Action::"SubmitTask",
        Action::"CancelTask"
    ],
    resource
) when {
    principal.tenant == resource.tenant
};

@id("pomelli-standard-permit-decide-approval")
permit (
    principal,
    action == Action::"DecideApproval",
    resource
) when {
    principal.tenant == resource.tenant
        && principal.scopes.contains("tasks:decide")
};
