"""Arch Map facts API v1. All paths and symbol identities are provider independent."""

from typing import Generic, Literal, Protocol, TypedDict, TypeVar, NotRequired
from .context import RepoContext

Direction = Literal["up", "down", "both"]
T = TypeVar("T")


class Snapshot(TypedDict):
    repo_path: str
    root: str
    commit: str | None
    worktree_fingerprint: str
    index_id: str
    engine: str
    engine_version: str
    indexed_at: str
    coverage: str
    build_context_fingerprint: str | None


class SymbolQuery(TypedDict):
    symbol: str
    file: NotRequired[str]
    language: NotRequired[str]
    kind: NotRequired[str]
    signature_hash: NotRequired[str]


class SymbolRef(TypedDict):
    file: str
    qualified_name: str
    kind: str
    language: str
    signature_hash: NotRequired[str]


class Symbol(SymbolRef, total=False):
    range: dict
    body_hash: str
    hash_version: str
    evidence: str


Relation = TypedDict("Relation", {"from": dict, "to": dict, "kind": str, "evidence": str, "certainty": str})


class ImpactGraph(TypedDict):
    seeds: list[SymbolRef]
    symbols: list[SymbolRef]
    relations: list[Relation]
    direction: Direction
    depth: int
    truncated: bool


class Result(TypedDict, Generic[T]):
    api_version: int
    status: str
    snapshot: Snapshot | None
    data: T | None
    warnings: list[str]
    error: dict | None
    request: dict | None


class Capabilities(TypedDict):
    api_version: int
    engine_version: str
    languages: list[str]
    operations: list[str]
    fingerprints: list[str]
    build_context: bool
    coverage_report: bool


class FactProvider(Protocol):
    def capabilities(self) -> Capabilities: ...
    def refresh(self, ctx: RepoContext) -> Result[Snapshot]: ...
    def locate(self, snapshot: Snapshot, query: SymbolQuery) -> Result[list[Symbol]]: ...
    def symbols_in_file(self, snapshot: Snapshot, file: str) -> Result[list[Symbol]]: ...
    def callers(self, snapshot: Snapshot, symbol: SymbolRef | SymbolQuery) -> Result[list[Relation] | list[Symbol]]: ...
    def callees(self, snapshot: Snapshot, symbol: SymbolRef | SymbolQuery) -> Result[list[Relation] | list[Symbol]]: ...
    def impact(
        self,
        snapshot: Snapshot,
        symbol: SymbolRef | SymbolQuery,
        direction: Direction = "up",
        depth: int = 3,
        limit: int = 200,
    ) -> Result[ImpactGraph | list[Symbol]]: ...
