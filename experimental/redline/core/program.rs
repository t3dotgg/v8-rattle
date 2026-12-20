// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/program.cc, experimental/redline/core/program.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::experimental::redline::copies::lib::mutex::call_once_scopes_closure;
use crate::experimental::redline::fast::ast::{Node, count_nodes};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::atomic::AtomicU32;
use crate::lib::memory::{
    UniquePtrProgram, UniquePtrScopeAnalysis, UniquePtrTree, default_delete, eq_unique_ptr, shared_ptr,
    shared_ptr_shared_ptr_default_delete,
};
use crate::lib::mutex::once_flag;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorU32Allocator;

/// Where a program came from.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lineage {
    /// "import", "generate", or the name of the mutator that produced it.
    pub origin: basic_string<i8>,
    /// For imports: the file path. For mutations: the mutator parameters.
    pub detail: basic_string<i8>,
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
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).origin);
        <basic_string<i8>>::construct(&raw mut (*this).detail);
        (*this).parent_hash = 0;
        (*this).parent_id = 0;
        (*this).chain = 0;
        (*this).partner_hash = 0;
        (*this).generation = 0;
        (*this).worker = -1;
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).origin, &raw const (*p1).origin);
        <basic_string<i8>>::construct_copy(&raw mut (*this).detail, &raw const (*p1).detail);
        (*this).parent_hash = (*p1).parent_hash;
        (*this).parent_id = (*p1).parent_id;
        (*this).chain = (*p1).chain;
        (*this).partner_hash = (*p1).partner_hash;
        (*this).generation = (*p1).generation;
        (*this).worker = (*p1).worker;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).origin, &raw mut (*p1).origin);
        <basic_string<i8>>::construct_move(&raw mut (*this).detail, &raw mut (*p1).detail);
        (*this).parent_hash = (*p1).parent_hash;
        (*this).parent_id = (*p1).parent_id;
        (*this).chain = (*p1).chain;
        (*this).partner_hash = (*p1).partner_hash;
        (*this).generation = (*p1).generation;
        (*this).worker = (*p1).worker;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).origin, &raw mut (*p1).origin);
        <basic_string<i8>>::assign_move(&raw mut (*this).detail, &raw mut (*p1).detail);
        (*this).parent_hash = (*p1).parent_hash;
        (*this).parent_id = (*p1).parent_id;
        (*this).chain = (*p1).chain;
        (*this).partner_hash = (*p1).partner_hash;
        (*this).generation = (*p1).generation;
        (*this).worker = (*p1).worker;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).detail);
        <basic_string<i8>>::destroy(&raw mut (*this).origin);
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
    pub edges: VectorU32Allocator,
    /// Edges set by a successful execution (all of them, not only new ones).
    pub edges_hit: u32,
    pub exec_time_us: usize,
    pub added_at_ms: usize,
    /// All edges the program reaches deterministically (set only when the
    /// seed strategy asks for it, see Selector::wants_hit_edges). The strategy
    /// consumes and clears it when the program is added.
    pub hit_edges: VectorU32Allocator,
    /// --- scheduler state (owned by the seed strategy, under the corpus lock) ---
    /// Edges of this program that were still rare when it was added.
    pub rare_edges: VectorU32Allocator,
    /// Uses as a parent (1 each) and as a splice partner (a fraction each).
    pub age: f64,
    /// --- scheduler feedback (updated concurrently by workers) ---
    /// Times this program was picked as a parent for mutation.
    pub picks: AtomicU32,
    /// Mutations of this program that produced a new corpus program.
    pub children: AtomicU32,
    pub tree: UniquePtrTree,
    pub source: basic_string<i8>,
    pub hash: usize,
    pub node_count: usize,
    pub lineage: Lineage,
    pub scopes_once: once_flag,
    pub scopes: UniquePtrScopeAnalysis,
}

impl Program {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrScopeAnalysis::destroy_2::<()>(&raw mut (*this).scopes);
        Lineage::destroy(&raw mut (*this).lineage);
        <basic_string<i8>>::destroy(&raw mut (*this).source);
        UniquePtrTree::destroy_2::<()>(&raw mut (*this).tree);
        VectorU32Allocator::destroy(&raw mut (*this).rare_edges);
        VectorU32Allocator::destroy(&raw mut (*this).hit_edges);
        VectorU32Allocator::destroy(&raw mut (*this).edges);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Program {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Program::destroy(this) }
}

impl Program {
    #[inline]
    pub unsafe fn tree(this: *const Self) -> *const Tree { (*this).tree.deref() }

    #[inline]
    pub unsafe fn source(this: *const Self) -> *const basic_string<i8> { &raw const (*this).source }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize { (*this).hash }

    #[inline]
    pub unsafe fn node_count(this: *const Self) -> usize { (*this).node_count }

    #[inline]
    pub unsafe fn lineage(this: *const Self) -> *const Lineage { &raw const (*this).lineage }

    /// A fresh mutable copy of the tree, for mutation.
    #[inline]
    pub unsafe fn copy_tree(this: *const Self) -> UniquePtrTree { Tree::copy((*this).tree.arrow()) }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).id = 0;
        (*this).edges = VectorU32Allocator::new();
        (*this).edges_hit = 0;
        (*this).exec_time_us = 0;
        (*this).added_at_ms = 0;
        (*this).hit_edges = VectorU32Allocator::new();
        (*this).rare_edges = VectorU32Allocator::new();
        (*this).age = 0.0;
        (*this).picks = AtomicU32::from_d(0);
        (*this).children = AtomicU32::from_d(0);
        (*this).tree = UniquePtrTree::new();
        <basic_string<i8>>::construct(&raw mut (*this).source);
        (*this).hash = 0;
        (*this).node_count = 0;
        Lineage::construct(&raw mut (*this).lineage);
        (*this).scopes_once = once_flag::new();
        (*this).scopes = UniquePtrScopeAnalysis::new();
    }

    pub unsafe fn hash_source(source: basic_string_view<i8, CharTraitsI8>) -> usize {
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
    pub unsafe fn from_tree(mut tree: UniquePtrTree, lineage: *mut Lineage) -> shared_ptr<Self> {
        let _tree = rt::guard(&raw mut tree);
        rt::object!(basic_string<i8>, source = print(Tree::root(tree.arrow()) as *const Node, &PrintOptions::new()));
        {
            rt::temp!(t, Lineage);
            rt::temp!(t_2, basic_string<i8>);
            Self::from_tree_with_source(
                UniquePtrTree::new_move(&raw mut tree),
                {
                    Lineage::construct_move(t.p(), lineage);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_move(t_2.p(), source);
                    t_2.live()
                },
            )
        }
    }

    /// Same, for a caller that already holds Print(tree->root()) (the default
    /// pretty form): saves printing the tree a second time.
    pub unsafe fn from_tree_with_source(
        mut tree: UniquePtrTree,
        lineage: *mut Lineage,
        source: *mut basic_string<i8>,
    ) -> shared_ptr<Self> {
        let _tree = rt::guard(&raw mut tree);
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        let mut program =
            <shared_ptr<Self>>::with_p::<UniquePtrProgram, Self, shared_ptr_shared_ptr_default_delete<Self, Self>>(p);
        let _program = rt::guard(&raw mut program);
        UniquePtrTree::assign_move_unique_ptr_move(&raw mut (*program.arrow()).tree, &raw mut tree);
        <basic_string<i8>>::assign_move(&raw mut (*program.arrow()).source, source);
        (*program.arrow()).hash =
            Self::hash_source(<basic_string<i8>>::to_string_view(&raw const (*program.arrow()).source));
        (*program.arrow()).node_count = count_nodes(Tree::root((*program.arrow()).tree.arrow()) as *const Node);
        Lineage::assign_move(&raw mut (*program.arrow()).lineage, lineage);
        core::mem::forget(_program);
        program
    }

    /// Parses `source` (nullptr with `error` set on failure).
    pub unsafe fn parse(
        source: basic_string_view<i8, CharTraitsI8>,
        lineage: *mut Lineage,
        error: *mut basic_string<i8>,
    ) -> shared_ptr<Self> {
        rt::object!(parse_error = ParseError::construct());
        rt::scoped!(UniquePtrTree, tree = Parser::parse_script(source, &ParseOptions::new(), parse_error));
        if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
            if !error.is_null() {
                <basic_string<i8>>::assign_str_str_2(error, &raw const (*parse_error).message);
            }
            return <shared_ptr<Self>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        {
            rt::temp!(t, Lineage);
            Self::from_tree(UniquePtrTree::new_move(&raw mut tree), {
                Lineage::construct_move(t.p(), lineage);
                t.live()
            })
        }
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
        UniquePtrScopeAnalysis::assign_move_unique_ptr_move(
            &raw mut (*((*this).this_ as *mut Program)).scopes,
            &mut rt::scoped(ScopeAnalysis::analyze((*(*this).this_).tree.get())).0,
        );
    }
}

impl Call for ScopesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ScopesClosure::call(this) }
}
