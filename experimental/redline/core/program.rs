// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/program.cc, experimental/redline/core/program.h

use crate::experimental::redline::copies::lib::mutex::call_once_scopes_closure;
use crate::experimental::redline::fast::ast::{Node, count_nodes};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::include::v8_maybe::Destroy;
use crate::lib::atomic::{AtomicBaseTrue, atomic};
use crate::lib::memory::{
    allocator, default_delete, eq_unique_ptr, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::mutex::once_flag;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::Call_2;
use crate::lib::vector::vector;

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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            origin: string::new_copy(&raw const (*other).origin),
            detail: string::new_copy(&raw const (*other).detail),
            parent_hash: (*other).parent_hash,
            parent_id: (*other).parent_id,
            chain: (*other).chain,
            partner_hash: (*other).partner_hash,
            generation: (*other).generation,
            worker: (*other).worker,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            origin: string::new_move(&raw mut (*other).origin),
            detail: string::new_move(&raw mut (*other).detail),
            parent_hash: (*other).parent_hash,
            parent_id: (*other).parent_id,
            chain: (*other).chain,
            partner_hash: (*other).partner_hash,
            generation: (*other).generation,
            worker: (*other).worker,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        string::assign_move(&raw mut (*this).origin, &raw mut (*other).origin);
        string::assign_move(&raw mut (*this).detail, &raw mut (*other).detail);
        (*this).parent_hash = (*other).parent_hash;
        (*this).parent_id = (*other).parent_id;
        (*this).chain = (*other).chain;
        (*this).partner_hash = (*other).partner_hash;
        (*this).generation = (*other).generation;
        (*this).worker = (*other).worker;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).detail);
        string::destroy(&raw mut (*this).origin);
    }
}

impl rt::Destroy for Lineage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Lineage) { Lineage::destroy(this) }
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
    pub picks: atomic<u32, AtomicBaseTrue<u32>>,
    /// Mutations of this program that produced a new corpus program.
    pub children: atomic<u32, AtomicBaseTrue<u32>>,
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
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::destroy_2::<()>(&raw mut (*this).scopes);
        Lineage::destroy(&raw mut (*this).lineage);
        string::destroy(&raw mut (*this).source);
        unique_ptr::<Tree, default_delete<Tree>>::destroy_2::<()>(&raw mut (*this).tree);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).rare_edges);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).hit_edges);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).edges);
    }
}

rt::forward!(Program as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Program {
    #[inline]
    pub unsafe fn tree(this: *const Self) -> *const Tree { (*this).tree.deref() }

    #[inline]
    pub unsafe fn source(this: *const Self) -> *const string { &raw const (*this).source }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize { (*this).hash }

    #[inline]
    pub unsafe fn node_count(this: *const Self) -> usize { (*this).node_count }

    #[inline]
    pub unsafe fn lineage(this: *const Self) -> *const Lineage { &raw const (*this).lineage }

    /// A fresh mutable copy of the tree, for mutation.
    #[inline]
    pub unsafe fn copy_tree(this: *const Self) -> unique_ptr<Tree, default_delete<Tree>> {
        Tree::copy((*this).tree.arrow())
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).id = 0;
        (*this).edges = vector::<u32, allocator<u32>>::new();
        (*this).edges_hit = 0;
        (*this).exec_time_us = 0;
        (*this).added_at_ms = 0;
        (*this).hit_edges = vector::<u32, allocator<u32>>::new();
        (*this).rare_edges = vector::<u32, allocator<u32>>::new();
        (*this).age = 0.0;
        (*this).picks = atomic::<u32, AtomicBaseTrue<u32>>::from_d(0);
        (*this).children = atomic::<u32, AtomicBaseTrue<u32>>::from_d(0);
        (*this).tree = unique_ptr::<Tree, default_delete<Tree>>::new();
        (*this).source = string::new();
        (*this).hash = 0;
        (*this).node_count = 0;
        (*this).lineage = Lineage::new();
        (*this).scopes_once = once_flag::new();
        (*this).scopes = unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::new();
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
    pub unsafe fn from_tree(
        mut tree: unique_ptr<Tree, default_delete<Tree>>,
        lineage: *mut Lineage,
    ) -> shared_ptr<Self> {
        let _tree = rt::guard(&raw mut tree);
        rt::object!(string, source = print(Tree::root(tree.arrow()) as *const Node, &PrintOptions::new()));
        Self::from_tree_with_source(
            unique_ptr::<Tree, default_delete<Tree>>::new_move(&raw mut tree),
            &mut rt::scoped(Lineage::new_move(lineage)).0,
            &mut rt::scoped(string::new_move(source)).0,
        )
    }

    /// Same, for a caller that already holds Print(tree->root()) (the default
    /// pretty form): saves printing the tree a second time.
    pub unsafe fn from_tree_with_source(
        mut tree: unique_ptr<Tree, default_delete<Tree>>,
        lineage: *mut Lineage,
        source: *mut string,
    ) -> shared_ptr<Self> {
        let _tree = rt::guard(&raw mut tree);
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        let mut program = <shared_ptr<Self>>::with_p::<
            unique_ptr<Self, default_delete<Self>>,
            Self,
            shared_ptr_shared_ptr_default_delete<Self, Self>,
        >(p);
        let _program = rt::guard(&raw mut program);
        unique_ptr::<Tree, default_delete<Tree>>::assign_move_unique_ptr(
            &raw mut (*program.arrow()).tree,
            &raw mut tree,
        );
        string::assign_move(&raw mut (*program.arrow()).source, source);
        (*program.arrow()).hash = Self::hash_source(string::to_string_view(&raw const (*program.arrow()).source));
        (*program.arrow()).node_count = count_nodes(Tree::root((*program.arrow()).tree.arrow()) as *const Node);
        Lineage::assign_move(&raw mut (*program.arrow()).lineage, lineage);
        core::mem::forget(_program);
        program
    }

    /// Parses `source` (nullptr with `error` set on failure).
    pub unsafe fn parse(source: string_view, lineage: *mut Lineage, error: *mut string) -> shared_ptr<Self> {
        rt::scoped!(ParseError, parse_error = ParseError::new());
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Parser::parse_script(source, &ParseOptions::new(), &raw mut parse_error));
        if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
            if !error.is_null() {
                string::assign_str_str_2(error, &raw const parse_error.message);
            }
            return <shared_ptr<Self>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        Self::from_tree(
            unique_ptr::<Tree, default_delete<Tree>>::new_move(&raw mut tree),
            &mut rt::scoped(Lineage::new_move(lineage)).0,
        )
    }

    /// Lazily computed scope analysis of the (immutable) tree.
    pub unsafe fn scopes(this: *const Self) -> *const ScopeAnalysis {
        call_once_scopes_closure(&raw mut (*(this as *mut Self)).scopes_once, &mut ScopesClosure { this_: this });
        (*(this as *mut Self)).scopes.deref()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopesClosure {
    pub this_: *const Program,
}

impl ScopesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::assign_move_unique_ptr(
            &raw mut (*((*this).this_ as *mut Program)).scopes,
            &mut rt::scoped(ScopeAnalysis::analyze((*(*this).this_).tree.get())).0,
        );
    }
}

rt::forward!(ScopesClosure as Call_2: call(this: *const Self) = Self::call);
