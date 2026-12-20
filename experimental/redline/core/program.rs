// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/program.cc, experimental/redline/core/program.h

use crate::experimental::redline::copies::lib::__mutex::once_flag::__Cr_call_once_Lambda_once_flag_ref_Lambda_ref_132_8709e;
use crate::experimental::redline::fast::ast::{CountNodes, Node};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__atomic::atomic::atomic_u32;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_ScopeAnalysis, unique_ptr_Tree};
use crate::lib::__mutex::once_flag::once_flag;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_BigO;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

impl Program {
    pub unsafe fn HashSource(source: basic_string_view<i8, char_traits_i8>) -> usize {
        // FNV-1a 64.
        let mut h: usize = 0xcbf29ce484222325;
        for ch in rt::values(source.begin().__i_, source.end().__i_) {
            let c = ch as u8;
            h ^= c as usize;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// Takes ownership of `tree`; prints it once to obtain the canonical source.
    pub unsafe fn FromTree(mut tree: unique_ptr_Tree, lineage: *mut Lineage) -> shared_ptr<Self> {
        let _tree = rt::guard(&raw mut tree);
        rt::local!(source, basic_string<i8>);
        Print(source, Tree::root(tree.op_arrow()) as *const Node, &PrintOptions::new());
        let _source = rt::guard(source);
        {
            rt::temp!(t_1, Lineage);
            rt::temp!(t_2, basic_string<i8>);
            Self::FromTree_string(
                unique_ptr_Tree::new(&raw mut tree),
                {
                    Lineage::redline_ctor_Lineage_ref_fcd03(t_1.p(), lineage);
                    t_1.live()
                },
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), source);
                    t_2.live()
                },
            )
        }
    }

    /// Same, for a caller that already holds Print(tree->root()) (the default
    /// pretty form): saves printing the tree a second time.
    pub unsafe fn FromTree_string(
        mut tree: unique_ptr_Tree,
        lineage: *mut Lineage,
        source: *mut basic_string<i8>,
    ) -> shared_ptr<Self> {
        let _tree = rt::guard(&raw mut tree);
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1);
        let mut program = <shared_ptr<Self>>::new_Program_0(p_1);
        let _program = rt::guard(&raw mut program);
        unique_ptr_Tree::op_assign_unique_ptr_Tree_ref(&raw mut (*program.op_arrow()).tree_, &raw mut tree);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*program.op_arrow()).source_, source);
        (*program.op_arrow()).hash_ =
            Self::HashSource(<basic_string<i8>>::to_string_view(&raw const (*program.op_arrow()).source_));
        (*program.op_arrow()).node_count_ =
            CountNodes(Tree::root((*program.op_arrow()).tree_.op_arrow()) as *const Node);
        Lineage::op_assign(&raw mut (*program.op_arrow()).lineage_, lineage);
        core::mem::forget(_program);
        program
    }

    /// Parses `source` (nullptr with `error` set on failure).
    pub unsafe fn Parse(
        source: basic_string_view<i8, char_traits_i8>,
        lineage: *mut Lineage,
        error: *mut basic_string<i8>,
    ) -> shared_ptr<Self> {
        rt::local!(parse_error, ParseError);
        ParseError::ctor(parse_error);
        let _parse_error = rt::guard(parse_error);
        let mut tree = Parser::ParseScript(source, &ParseOptions::new(), parse_error);
        let _tree = rt::guard(&raw mut tree);
        if op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
            if !error.is_null() {
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(error, &raw const (*parse_error).message);
            }
            return <shared_ptr<Self>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>());
        }
        {
            rt::temp!(t_1, Lineage);
            Self::FromTree(unique_ptr_Tree::new(&raw mut tree), {
                Lineage::redline_ctor_Lineage_ref_fcd03(t_1.p(), lineage);
                t_1.live()
            })
        }
    }

    /// Lazily computed scope analysis of the (immutable) tree.
    pub unsafe fn scopes(this: *const Self) -> *const ScopeAnalysis {
        __Cr_call_once_Lambda_once_flag_ref_Lambda_ref_132_8709e(
            &raw mut (*(this as *mut Self)).scopes_once_,
            &mut Program_scopes_Lambda { this_: this },
        );
        (*(this as *mut Self)).scopes_.op_deref()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Program_scopes_Lambda {
    pub this_: *const Program,
}

impl Program_scopes_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        unique_ptr_ScopeAnalysis::op_assign_unique_ptr_ScopeAnalysis_ref(
            &raw mut (*((*this).this_ as *mut Program)).scopes_,
            &mut rt::scoped(ScopeAnalysis::Analyze((*(*this).this_).tree_.get())).0,
        );
    }
}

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

impl rt::Destroy for Lineage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Lineage) { Lineage::dtor(this) }
}

impl Lineage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).origin);
        <basic_string<i8>>::ctor(&raw mut (*this).detail);
        (*this).parent_hash = 0;
        (*this).parent_id = 0;
        (*this).chain = 0;
        (*this).partner_hash = 0;
        (*this).generation = 0;
        (*this).worker = -1;
    }

    #[inline]
    pub unsafe fn redline_ctor_Lineage_ref_fa2f5(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).origin, &raw const (*p1).origin);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).detail, &raw const (*p1).detail);
        (*this).parent_hash = (*p1).parent_hash;
        (*this).parent_id = (*p1).parent_id;
        (*this).chain = (*p1).chain;
        (*this).partner_hash = (*p1).partner_hash;
        (*this).generation = (*p1).generation;
        (*this).worker = (*p1).worker;
    }

    #[inline]
    pub unsafe fn redline_ctor_Lineage_ref_fcd03(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).origin, &raw mut (*p1).origin);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).detail, &raw mut (*p1).detail);
        (*this).parent_hash = (*p1).parent_hash;
        (*this).parent_id = (*p1).parent_id;
        (*this).chain = (*p1).chain;
        (*this).partner_hash = (*p1).partner_hash;
        (*this).generation = (*p1).generation;
        (*this).worker = (*p1).worker;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).origin, &raw mut (*p1).origin);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).detail, &raw mut (*p1).detail);
        (*this).parent_hash = (*p1).parent_hash;
        (*this).parent_id = (*p1).parent_id;
        (*this).chain = (*p1).chain;
        (*this).partner_hash = (*p1).partner_hash;
        (*this).generation = (*p1).generation;
        (*this).worker = (*p1).worker;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).detail);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).origin);
    }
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
    pub edges: vector_BigO,
    /// Edges set by a successful execution (all of them, not only new ones).
    pub edges_hit: u32,
    pub exec_time_us: usize,
    pub added_at_ms: usize,
    /// All edges the program reaches deterministically (set only when the
    /// seed strategy asks for it, see Selector::WantsHitEdges). The strategy
    /// consumes and clears it when the program is added.
    pub hit_edges: vector_BigO,
    /// --- scheduler state (owned by the seed strategy, under the corpus lock) ---
    /// Edges of this program that were still rare when it was added.
    pub rare_edges: vector_BigO,
    /// Uses as a parent (1 each) and as a splice partner (a fraction each).
    pub age: f64,
    /// --- scheduler feedback (updated concurrently by workers) ---
    /// Times this program was picked as a parent for mutation.
    pub picks: atomic_u32,
    /// Mutations of this program that produced a new corpus program.
    pub children: atomic_u32,
    pub tree_: unique_ptr_Tree,
    pub source_: basic_string<i8>,
    pub hash_: usize,
    pub node_count_: usize,
    pub lineage_: Lineage,
    pub scopes_once_: once_flag,
    pub scopes_: unique_ptr_ScopeAnalysis,
}

impl Program {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ScopeAnalysis::__Cr_dtor_e7687(&raw mut (*this).scopes_);
        Lineage::dtor(&raw mut (*this).lineage_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).source_);
        unique_ptr_Tree::__Cr_dtor_78677(&raw mut (*this).tree_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).rare_edges);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).hit_edges);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).edges);
    }

    #[inline]
    pub unsafe fn tree(this: *const Self) -> *const Tree { (*this).tree_.op_deref() }

    #[inline]
    pub unsafe fn source(this: *const Self) -> *const basic_string<i8> { &raw const (*this).source_ }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize { (*this).hash_ }

    #[inline]
    pub unsafe fn node_count(this: *const Self) -> usize { (*this).node_count_ }

    #[inline]
    pub unsafe fn lineage(this: *const Self) -> *const Lineage { &raw const (*this).lineage_ }

    /// A fresh mutable copy of the tree, for mutation.
    #[inline]
    pub unsafe fn CopyTree(this: *const Self) -> unique_ptr_Tree { Tree::Copy_((*this).tree_.op_arrow()) }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).id = 0;
        (*this).edges = vector_BigO::new();
        (*this).edges_hit = 0;
        (*this).exec_time_us = 0;
        (*this).added_at_ms = 0;
        (*this).hit_edges = vector_BigO::new();
        (*this).rare_edges = vector_BigO::new();
        (*this).age = 0.0;
        (*this).picks = atomic_u32::__Cr_new_T_c444d(0);
        (*this).children = atomic_u32::__Cr_new_T_c444d(0);
        (*this).tree_ = unique_ptr_Tree::new_157();
        <basic_string<i8>>::ctor(&raw mut (*this).source_);
        (*this).hash_ = 0;
        (*this).node_count_ = 0;
        Lineage::ctor(&raw mut (*this).lineage_);
        (*this).scopes_once_ = once_flag::new();
        (*this).scopes_ = unique_ptr_ScopeAnalysis::new_157();
    }
}
