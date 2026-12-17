# Ordinary unbound RESOURCE assignment

Measured ordinary rule-level literal-member `setvar:RESOURCE.member=value` assignments made before `initcol:resource` are no-ops: they do not create a value under an empty key or in a separate unbound namespace. Later assignments while the collection is bound work normally. This also distinguishes an unbound collection from an explicitly bound collection whose member is absent; host `ResourceCollection::bind` validation is unchanged.

The permanent regression checks that an unbound assignment followed by an unbound RESOURCE read still observes the empty value, later binding and bound assignment are visible, and TX assignment remains functional. Colon and dot spellings, ordinary phases, cross-rule observation, a fresh transaction, and host validation are covered. The public original physical fixture was not available; the retained paired evidence package records the reconstruction and its limitations at `verification/T2119-resource-rhs/`.
