// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/program.cc, experimental/redline/core/program.h

use crate::experimental::redline::copies::lib::mutex::call_once_scopes_closure;
use crate::experimental::redline::fast::ast::count_nodes;
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::memory::{
    ProgramPtr, allocator, default_delete, eq_unique_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::mutex::once_flag;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

/// Where a program came from.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lineage {
    /// "import", "generate", or the name of the mutator that produced it.
    pub origin: string,
    /// For imports: the file path. For mutations: the mutator parameters.
    pub detail: string,
    /// The immediate parent (which may be an intermediate program of a chain
    /// of consecutive mutations that never entered the corpus) ...
    pub parent_hash: usize,
    /// ... and the corpus program the chain started from (0: none).
    pub parent_id: u32,
    /// Mutations applied since that corpus program (1: a direct child).
    pub chain: i32,
    /// For splice/combine: the second parent.
    pub partner_hash: usize,
    pub generation: i32,
    pub worker: i32,
}

impl Lineage {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            origin: string::new(),
            detail: string::new(),
            parent_hash: 0,
            parent_id: 0,
            chain: 0,
            partner_hash: 0,
            generation: 0,
            worker: -1,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            origin: string::new_copy(other.origin.p()),
            detail: string::new_copy(other.detail.p()),
            parent_hash: other.parent_hash,
            parent_id: other.parent_id,
            chain: other.chain,
            partner_hash: other.partner_hash,
            generation: other.generation,
            worker: other.worker,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            origin: string::new_move(other.origin.p()),
            detail: string::new_move(other.detail.p()),
            parent_hash: other.parent_hash,
            parent_id: other.parent_id,
            chain: other.chain,
            partner_hash: other.partner_hash,
            generation: other.generation,
            worker: other.worker,
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.origin.assign_move(other.origin.p());
        self.detail.assign_move(other.detail.p());
        self.m().parent_hash = other.parent_hash;
        self.m().parent_id = other.parent_id;
        self.m().chain = other.chain;
        self.m().partner_hash = other.partner_hash;
        self.m().generation = other.generation;
        self.m().worker = other.worker;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.detail.destroy();
        self.origin.destroy();
    }
}

impl rt::Destroy for Lineage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Lineage) { Lineage::destroy(&*this) }
}

/// A JavaScript program held by the fuzzer. Immutable once created: mutators
/// copy the tree. Corpus bookkeeping fields (id, edges) are assigned by the
/// coordinator before the program is published.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Program {
    /// --- corpus bookkeeping (written once by the coordinator) ---
    pub id: u32,
    /// Deterministic edges this program contributed when it was added.
    pub edges: vector<u32, allocator<u32>>,
    /// Edges set by a successful execution (all of them, not only new ones).
    pub edges_hit: u32,
    pub exec_time_us: usize,
    pub added_at_ms: usize,
    /// All edges the program reaches deterministically (set only when the
    /// seed strategy asks for it, see Selector::wants_hit_edges). The strategy
    /// consumes and clears it when the program is added.
    pub hit_edges: vector<u32, allocator<u32>>,
    /// --- scheduler state (owned by the seed strategy, under the corpus lock) ---
    /// Edges of this program that were still rare when it was added.
    pub rare_edges: vector<u32, allocator<u32>>,
    /// Uses as a parent (1 each) and as a splice partner (a fraction each).
    pub age: f64,
    /// --- scheduler feedback (updated concurrently by workers) ---
    /// Times this program was picked as a parent for mutation.
    pub picks: atomic<u32, __atomic_base<u32>>,
    /// Mutations of this program that produced a new corpus program.
    pub children: atomic<u32, __atomic_base<u32>>,
    pub tree: unique_ptr<Tree, default_delete<Tree>>,
    pub source: string,
    pub hash: usize,
    pub node_count: usize,
    pub lineage: Lineage,
    pub scopes_once: once_flag,
    pub scopes: unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>,
}

impl Program {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.scopes.destroy::<(), (), (), ()>();
        self.lineage.destroy();
        self.source.destroy();
        self.tree.destroy::<(), (), (), ()>();
        self.rare_edges.destroy();
        self.hit_edges.destroy();
        self.edges.destroy();
    }

    #[inline]
    pub unsafe fn tree(&self) -> Ptr<Tree> { self.tree.deref() }

    #[inline]
    pub unsafe fn source(&self) -> Ptr<string> { self.source.p() }

    #[inline]
    pub unsafe fn hash(&self) -> usize { self.hash }

    #[inline]
    pub unsafe fn node_count(&self) -> usize { self.node_count }

    #[inline]
    pub unsafe fn lineage(&self) -> Ptr<Lineage> { self.lineage.p() }

    /// A fresh mutable copy of the tree, for mutation.
    #[inline]
    pub unsafe fn copy_tree(&self) -> unique_ptr<Tree, default_delete<Tree>> { self.tree.copy() }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().id = 0;
        self.m().edges = vector::<u32, allocator<u32>>::new();
        self.m().edges_hit = 0;
        self.m().exec_time_us = 0;
        self.m().added_at_ms = 0;
        self.m().hit_edges = vector::<u32, allocator<u32>>::new();
        self.m().rare_edges = vector::<u32, allocator<u32>>::new();
        self.m().age = 0.0;
        self.m().picks = atomic::<u32, __atomic_base<u32>>::from_value(0);
        self.m().children = atomic::<u32, __atomic_base<u32>>::from_value(0);
        self.m().tree = unique_ptr::<Tree, default_delete<Tree>>::new();
        self.m().source = string::new();
        self.m().hash = 0;
        self.m().node_count = 0;
        self.m().lineage = Lineage::new();
        self.m().scopes_once = once_flag::new();
        self.m().scopes = unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::new();
    }

    pub unsafe fn hash_source(source: string_view) -> usize {
        // FNV-1a 64.
        let mut h: usize = 0xcbf29ce484222325;
        for ch in rt::values(source.begin().__i, source.end().__i) {
            let c = ch as u8;
            h ^= c as usize;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// Takes ownership of `tree`; prints it once to obtain the canonical source.
    pub unsafe fn from_tree(mut tree: unique_ptr<Tree, default_delete<Tree>>, lineage: Ptr<Lineage>) -> ProgramPtr {
        let _tree = rt::guard(tree.p());
        rt::object!(string, source = print(tree.root().cast(), Ptr::to(&mut PrintOptions::new())));
        Self::from_tree_with_source(
            unique_ptr::new_move(tree.p()),
            Ptr::to(&mut rt::scoped(Lineage::new_move(lineage)).0),
            Ptr::to(&mut rt::scoped(string::new_move(source)).0),
        )
    }

    /// Same, for a caller that already holds Print(tree->root()) (the default
    /// pretty form): saves printing the tree a second time.
    pub unsafe fn from_tree_with_source(
        mut tree: unique_ptr<Tree, default_delete<Tree>>,
        lineage: Ptr<Lineage>,
        source: Ptr<string>,
    ) -> ProgramPtr {
        let _tree = rt::guard(tree.p());
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct();
        let mut program = ProgramPtr::with_ptr::<shared_ptr_shared_ptr_default_delete<Self, Self>>(p);
        let _program = rt::guard(program.p());
        program.tree.assign_move::<(), (), ()>(tree.p());
        program.source.assign_move(source);
        program.m().hash = Self::hash_source(program.source.to_basic_string_view());
        program.m().node_count = count_nodes(program.tree.root().cast());
        program.lineage.assign_move(lineage);
        core::mem::forget(_program);
        program
    }

    /// Parses `source` (nullptr with `error` set on failure).
    pub unsafe fn parse(source: string_view, lineage: Ptr<Lineage>, error: Ptr<string>) -> ProgramPtr {
        rt::scoped!(ParseError, parse_error = ParseError::new());
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Parser::parse_script(source, Ptr::to(&mut ParseOptions::new()), parse_error.p()));
        if eq_unique_ptr(tree, Ptr::null()) {
            if !error.is_null() {
                error.assign_str_str_2(parse_error.message.p());
            }
            return ProgramPtr::from_ptrrtcvoid(Ptr::null());
        }
        Self::from_tree(unique_ptr::new_move(tree.p()), Ptr::to(&mut rt::scoped(Lineage::new_move(lineage)).0))
    }

    /// Lazily computed scope analysis of the (immutable) tree.
    pub unsafe fn scopes(&self) -> Ptr<ScopeAnalysis> {
        call_once_scopes_closure(self.scopes_once.p(), Ptr::to(&mut ScopesClosure { this_: self.p() }));
        self.scopes.deref()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopesClosure {
    pub this_: Ptr<Program>,
}

impl ScopesClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.this_
            .scopes
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(ScopeAnalysis::analyze(self.this_.tree.get())).0));
    }
}
