// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/builder.cc, experimental/redline/core/builder.h

use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_string_view};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_string_i32};
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8_string_ref;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, FlatHashSetPolicy_string_view, flat_hash_set_string_view_8258,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f, container_internal_raw_hash_set_60269,
};
use crate::third_party::libc__::src::src::string::to_string_i32;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::__algorithm::find_if::find_if_307e;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::ast_builder::{Anchor, Block};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::known_keys::DeriveKnownKeys;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::random::Random;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{
    ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, BinaryExpression, BlockStatement, CallExpression,
    ClassBody, ClassDeclaration, ClassExpression, ConditionalExpression, Expression, ExpressionStatement,
    ForInStatement, ForOfStatement, FunctionData, FunctionDeclaration, FunctionExpression, Identifier,
    LabeledStatement, LogicalExpression, MemberExpression, MethodDefinition, NewExpression, Node, NodeKind,
    ObjectExpression, PrivateIdentifier, Program, Property, PropertyDefinition, SequenceExpression, SpreadElement,
    Statement, TaggedTemplateExpression, UnaryExpression, VariableDeclarator, binary_op,
    fast_AsClassData_Node_ptr_755c8, fast_AsFunctionData_Node_ptr_f1f4a,
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3bfc9, fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c3c7f,
    fast_Walk_Node_ptr_Lambda_ref_752_04ae7, fast_Walk_Node_ptr_Lambda_ref_752_4096d,
    fast_Walk_Node_ptr_Lambda_ref_752_93e71, fast_Walk_Node_ptr_Lambda_ref_752_96783,
    fast_Walk_Node_ptr_Lambda_ref_752_b61f1, method_kind, node_kind, property_kind, unary_op,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast_visit::fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_71bb0;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis, binding_kind};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::lib::__memory::unique_ptr::unique_ptr_ScopeAnalysis;
#[cfg(feature = "redline")]
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Identifier_ptr_0287e, __Cr_vector_Node_ptr_bfb49,
    __Cr_vector_Slot_60d2d, __Cr_vector_Statement_ptr_35b77, vector_Binding_ptr, vector_KnownKey, vector_MemberSlot,
    vector_PrivateName, vector_Variable,
};
#[cfg(feature = "redline")]
use crate::lib::unordered_map::unordered_map_string_view_BindingInfo;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_Binding_ptr_Hash_6e52;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_FlatHashSetPolicy_string_view_const_iterator;

pub unsafe fn JsTypeName(type_: JsType) -> *const i8 {
    match type_ {
        js_type::kUnknown => return c"unknown".as_ptr(),
        js_type::kNumber => return c"number".as_ptr(),
        js_type::kString => return c"string".as_ptr(),
        js_type::kBoolean => return c"boolean".as_ptr(),
        js_type::kBigInt => return c"bigint".as_ptr(),
        js_type::kSymbol => return c"symbol".as_ptr(),
        js_type::kNullish => return c"nullish".as_ptr(),
        js_type::kArray => return c"array".as_ptr(),
        js_type::kObject => return c"object".as_ptr(),
        js_type::kFunction => return c"function".as_ptr(),
        js_type::kClass => return c"class".as_ptr(),
        js_type::kRegExp => return c"regexp".as_ptr(),
        js_type::kMap => return c"map".as_ptr(),
        js_type::kSet => return c"set".as_ptr(),
        js_type::kPromise => return c"promise".as_ptr(),
        js_type::kTypedArray => return c"typedarray".as_ptr(),
        js_type::kArrayBuffer => return c"arraybuffer".as_ptr(),
        js_type::kDate => return c"date".as_ptr(),
        js_type::kError => return c"error".as_ptr(),
        js_type::kDataView => return c"dataview".as_ptr(),
        js_type::kSharedArrayBuffer => return c"sharedarraybuffer".as_ptr(),
        js_type::kWeakMap => return c"weakmap".as_ptr(),
        js_type::kWeakSet => return c"weakset".as_ptr(),
        js_type::kWeakRef => return c"weakref".as_ptr(),
        js_type::kFinalizationRegistry => return c"finalizationregistry".as_ptr(),
        js_type::kIterator => return c"iterator".as_ptr(),
        js_type::kDisposableStack => return c"disposablestack".as_ptr(),
        js_type::kAsyncDisposableStack => return c"asyncdisposablestack".as_ptr(),
        js_type::kTemporalInstant => return c"temporal.instant".as_ptr(),
        js_type::kTemporalDuration => return c"temporal.duration".as_ptr(),
        js_type::kTemporalPlainDate => return c"temporal.plaindate".as_ptr(),
        js_type::kTemporalPlainTime => return c"temporal.plaintime".as_ptr(),
        js_type::kTemporalPlainDateTime => return c"temporal.plaindatetime".as_ptr(),
        js_type::kTemporalPlainYearMonth => return c"temporal.plainyearmonth".as_ptr(),
        js_type::kTemporalPlainMonthDay => return c"temporal.plainmonthday".as_ptr(),
        js_type::kTemporalZonedDateTime => return c"temporal.zoneddatetime".as_ptr(),
        js_type::kIntlLocale => return c"intl.locale".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn ctor(this: *mut Self, tree: *mut Tree, rng: *mut Random) {
        (*this).tree_ = tree;
        (*this).rng_ = rng;
        (*this).scopes_ = unique_ptr_ScopeAnalysis::new_157();
        (*this).parents_ = __Cr_vector_Node_ptr_bfb49::new();
        (*this).parents_valid_ = false;
        (*this).used_names_ = flat_hash_set_string_view_8258::absl_new_4ccbb();
        (*this).used_names_valid_ = false;
        (*this).name_counters_ = unordered_map_string_i32::new();
        (*this).binding_info_ = unordered_map_string_view_BindingInfo::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_string_view_BindingInfo::__Cr_dtor_08618(&raw mut (*this).binding_info_);
        unordered_map_string_i32::__Cr_dtor_6a15f(&raw mut (*this).name_counters_);
        flat_hash_set_string_view_8258::absl_dtor_06353(&raw mut (*this).used_names_);
        __Cr_vector_Node_ptr_bfb49::__Cr_dtor_6810b(&raw mut (*this).parents_);
        unique_ptr_ScopeAnalysis::__Cr_dtor_e7687(&raw mut (*this).scopes_);
    }

    /// Must be called after every structural edit done outside the Builder's
    /// own primitives.
    pub unsafe fn Invalidate(this: *mut Self) {
        unique_ptr_ScopeAnalysis::reset_ScopeAnalysis_ptr(
            &raw mut (*this).scopes_,
            std::ptr::null_mut::<ScopeAnalysis>(),
        );
        (*this).parents_valid_ = false;
        // used_names_ only grows; names of removed code stay reserved, which is
        // harmless.
    }
}

/// Assigns pre-order positions: start on entry, end on exit, each unique.
/// Scope analysis orders declarations and references by these positions
/// (TDZ approximation), so after edits they must reflect tree order rather
/// than the original source offsets, and synthesized nodes must have them.
#[cfg(feature = "redline")]
pub unsafe fn Renumber(node: *mut Node, mut counter: *mut i32) {
    let v_1 = *counter;
    *counter = v_1.wrapping_add(1);
    (*node).start = v_1;
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3bfc9(node, &mut Renumber_Lambda { counter: &raw mut counter });
    let v_2 = *counter;
    *counter = v_2.wrapping_add(1);
    (*node).end = v_2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Renumber_Lambda {
    pub counter: *mut *mut i32,
}

impl Renumber_Lambda {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) { Renumber(child, *(*this).counter); }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn EnsureAnalysis(this: *mut Self) {
        if !op_eq::<ScopeAnalysis, __Cr_default_delete_b7b17<ScopeAnalysis>>(
            (*this).scopes_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return;
        }
        let mut counter: i32 = 0;
        Renumber(Tree::root((*this).tree_) as *mut Node, &raw mut counter);
        unique_ptr_ScopeAnalysis::op_assign_unique_ptr_ScopeAnalysis_ref(
            &raw mut (*this).scopes_,
            &mut rt::scoped(ScopeAnalysis::Analyze((*this).tree_)).0,
        );
    }

    /// Scope analysis and parent map, (re)computed on demand.
    pub unsafe fn scopes(this: *mut Self) -> *mut ScopeAnalysis {
        Self::EnsureAnalysis(this);
        (*this).scopes_.op_deref()
    }

    pub unsafe fn BuildParentMap(this: *mut Self) {
        __Cr_vector_Node_ptr_bfb49::assign_usize_T(
            &raw mut (*this).parents_,
            Tree::id_limit((*this).tree_) as usize,
            &std::ptr::null_mut::<Node>(),
        );
        fast_Walk_Node_ptr_Lambda_ref_752_b61f1::<Builder_BuildParentMap_Lambda>(
            Tree::root((*this).tree_) as *mut Node,
            &mut Builder_BuildParentMap_Lambda { this_: this },
        );
        (*this).parents_valid_ = true;
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_BuildParentMap_Lambda {
    pub this_: *mut Builder,
}

#[cfg(feature = "redline")]
impl Builder_BuildParentMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut node: *mut Node) -> bool {
        fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c3c7f(
            node,
            &mut Builder_BuildParentMap_Lambda_call_Lambda { this_: (*this).this_, node: &raw mut node },
        );
        true
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_BuildParentMap_Lambda_call_Lambda {
    pub this_: *mut Builder,
    pub node: *mut *mut Node,
}

#[cfg(feature = "redline")]
impl Builder_BuildParentMap_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        if (*child).id as usize >= __Cr_vector_Node_ptr_bfb49::size(&raw const (*(*this).this_).parents_) {
            __Cr_vector_Node_ptr_bfb49::resize_T(
                &raw mut (*(*this).this_).parents_,
                (*child).id.wrapping_add(1) as usize,
                &std::ptr::null_mut::<Node>(),
            );
        }
        *__Cr_vector_Node_ptr_bfb49::op_index(&raw mut (*(*this).this_).parents_, (*child).id as usize) = *(*this).node;
    }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn ParentOf(this: *mut Self, node: *mut Node) -> *mut Node {
        if !(*this).parents_valid_ {
            Self::BuildParentMap(this);
        }
        if ((*node).id as usize) < __Cr_vector_Node_ptr_bfb49::size(&raw const (*this).parents_) {
            *__Cr_vector_Node_ptr_bfb49::op_index(&raw mut (*this).parents_, (*node).id as usize)
        } else {
            std::ptr::null_mut::<Node>()
        }
    }

    // --- statement lists ---------------------------------------------------------

    pub unsafe fn LeadingDirectives(list: *const __Cr_vector_Statement_ptr_35b77) -> i32 {
        let mut n: i32 = 0;
        for s in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin_const(list).__i_,
            __Cr_vector_Statement_ptr_35b77::end_const(list).__i_,
        ) {
            let e = Node::As::<ExpressionStatement, { ExpressionStatement::kKind }>(s as *mut Node);
            if e.is_null() || !(*e).is_directive {
                break;
            }
            n = n.wrapping_add(1);
        }
        n
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_ForEachStatementList_Lambda<F> {
    pub f: *mut F,
}

#[cfg(feature = "redline")]
impl Builder {
    /// Every insertion point (after directive prologues).
    pub unsafe fn InsertionSlots(ret: *mut __Cr_vector_Slot_60d2d, this: *mut Self) {
        *ret = __Cr_vector_Slot_60d2d::new();
        let _slots = rt::guard(ret);
        Self::redline_ForEachStatementList_Lambda_Lambda_ref_171_b05c5(
            this,
            &mut Builder_InsertionSlots_Lambda { slots: ret },
        );
        core::mem::forget(_slots);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_InsertionSlots_Lambda {
    pub slots: *mut __Cr_vector_Slot_60d2d,
}

#[cfg(feature = "redline")]
impl Builder_InsertionSlots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, list: *mut __Cr_vector_Statement_ptr_35b77, owner: *mut Node) {
        let first = Builder::LeadingDirectives(list) as usize;
        let mut i = first;
        while i <= __Cr_vector_Statement_ptr_35b77::size(list) {
            __Cr_vector_Slot_60d2d::__Cr_push_back_T_6da8b((*this).slots, &mut Builder_Slot { list, index: i, owner });
            i = i.wrapping_add(1);
        }
    }
}

#[cfg(feature = "redline")]
impl Builder {
    /// Every existing statement position.
    pub unsafe fn StatementSlots(ret: *mut __Cr_vector_Slot_60d2d, this: *mut Self) {
        *ret = __Cr_vector_Slot_60d2d::new();
        let _slots = rt::guard(ret);
        Self::redline_ForEachStatementList_Lambda_Lambda_ref_171_13c0d(
            this,
            &mut Builder_StatementSlots_Lambda { slots: ret },
        );
        core::mem::forget(_slots);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_StatementSlots_Lambda {
    pub slots: *mut __Cr_vector_Slot_60d2d,
}

#[cfg(feature = "redline")]
impl Builder_StatementSlots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, list: *mut __Cr_vector_Statement_ptr_35b77, owner: *mut Node) {
        let first = Builder::LeadingDirectives(list) as usize;
        let mut i = first;
        while i < __Cr_vector_Statement_ptr_35b77::size(list) {
            __Cr_vector_Slot_60d2d::__Cr_push_back_T_6da8b((*this).slots, &mut Builder_Slot { list, index: i, owner });
            i = i.wrapping_add(1);
        }
    }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn RandomInsertionSlot(this: *mut Self) -> Builder_Slot {
        rt::local!(slots, __Cr_vector_Slot_60d2d);
        Self::InsertionSlots(slots, this);
        let _slots = rt::guard(slots);
        if __Cr_vector_Slot_60d2d::empty(slots) {
            return Builder_Slot {
                list: &raw mut (*Tree::root((*this).tree_)).body,
                index: 0,
                owner: Tree::root((*this).tree_) as *mut Node,
            };
        }
        *Random::Pick_83::<Builder_Slot>((*this).rng_, slots)
    }

    pub unsafe fn RandomStatementSlot(this: *mut Self) -> Builder_Slot {
        rt::local!(slots, __Cr_vector_Slot_60d2d);
        Self::StatementSlots(slots, this);
        let _slots = rt::guard(slots);
        if __Cr_vector_Slot_60d2d::empty(slots) {
            return Builder_Slot {
                list: std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                index: 0,
                owner: std::ptr::null_mut::<Node>(),
            };
        }
        *Random::Pick_83::<Builder_Slot>((*this).rng_, slots)
    }

    /// The slot holding `statement`, if it sits in a statement list.
    pub unsafe fn SlotOf(this: *mut Self, mut statement: *mut Statement) -> Builder_Slot {
        let mut result = Builder_Slot::new();
        Self::redline_ForEachStatementList_Lambda_Lambda_ref_171_3015b(
            this,
            &mut Builder_SlotOf_Lambda { result: &raw mut result, statement: &raw mut statement },
        );
        result
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_SlotOf_Lambda {
    pub result: *mut Builder_Slot,
    pub statement: *mut *mut Statement,
}

#[cfg(feature = "redline")]
impl Builder_SlotOf_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, list: *mut __Cr_vector_Statement_ptr_35b77, owner: *mut Node) {
        if Builder_Slot::valid((*this).result) {
            return;
        }
        let mut i: usize = 0;
        while i < __Cr_vector_Statement_ptr_35b77::size(list) {
            if *__Cr_vector_Statement_ptr_35b77::op_index(list, i) == *(*this).statement {
                *(*this).result = Builder_Slot { list, index: i, owner };
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn AnchorNodeFor(this: *mut Self, slot: *const Builder_Slot, position: *mut i32) -> *mut Node {
        // Code inserted at `slot` sees what the previous statement sees (or what
        // the owner sees for the first position).
        let anchor: *mut Node = if (*slot).index > 0 {
            *__Cr_vector_Statement_ptr_35b77::op_index((*slot).list, (*slot).index.wrapping_sub(1)) as *mut Node
        } else {
            (*slot).owner
        };
        if !position.is_null() {
            *position = if (*slot).index > 0 { (*anchor).end } else { (*anchor).start };
            if *position < 0 {
                *position = 0;
            }
        }
        anchor
    }

    /// Inserts `statement` at `slot` (anchoring its source positions so that
    /// scope analysis orders it correctly) and invalidates analyses.
    pub unsafe fn Insert(this: *mut Self, slot: *const Builder_Slot, statement: *mut Statement) {
        let mut position: i32 = 0;
        Self::AnchorNodeFor(this, slot, &raw mut position);
        Anchor(statement as *mut Node, position);
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_d1c23(
            (*slot).list,
            __wrap_iter::<*const *mut Statement>::new_T_56(
                __Cr_vector_Statement_ptr_35b77::begin((*slot).list)
                    .__Cr_op_add_isize_const_972f5((*slot).index as isize),
            ),
            &raw const statement,
        );
        Self::Invalidate(this);
    }

    pub unsafe fn InsertAll(
        this: *mut Self,
        slot: *const Builder_Slot,
        statements: *const __Cr_vector_Statement_ptr_35b77,
    ) {
        let mut cursor = *slot;
        for statement in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin_const(statements).__i_,
            __Cr_vector_Statement_ptr_35b77::end_const(statements).__i_,
        ) {
            Self::Insert(this, &raw const cursor, statement);
            cursor.index = cursor.index.wrapping_add(1);
        }
    }

    pub unsafe fn Remove(this: *mut Self, slot: *const Builder_Slot) -> *mut Statement {
        if !Builder_Slot::valid(slot) || (*slot).index >= __Cr_vector_Statement_ptr_35b77::size((*slot).list) {
            return std::ptr::null_mut::<Statement>();
        }
        let removed = *__Cr_vector_Statement_ptr_35b77::op_index((*slot).list, (*slot).index);
        __Cr_vector_Statement_ptr_35b77::__Cr_erase_T_95407(
            (*slot).list,
            __wrap_iter::<*const *mut Statement>::new_T_56(
                __Cr_vector_Statement_ptr_35b77::begin((*slot).list)
                    .__Cr_op_add_isize_const_972f5((*slot).index as isize),
            ),
        );
        Self::Invalidate(this);
        removed
    }

    /// Replaces `old_node` with `new_node` wherever it is referenced from its
    /// parent. Returns false if `old_node` has no parent.
    pub unsafe fn Replace(this: *mut Self, mut old_node: *mut Node, mut new_node: *mut Node) -> bool {
        let parent = Self::ParentOf(this, old_node);
        if parent.is_null() {
            return false;
        }
        let mut replaced = false;
        fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_71bb0(
            parent,
            &mut Builder_Replace_Lambda {
                old_node: &raw mut old_node,
                new_node: &raw mut new_node,
                replaced: &raw mut replaced,
            },
        );
        if replaced {
            if (*old_node).start >= 0 {
                Anchor(new_node, (*old_node).start);
            }
            Self::Invalidate(this);
        }
        replaced
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_Replace_Lambda {
    pub old_node: *mut *mut Node,
    pub new_node: *mut *mut Node,
    pub replaced: *mut bool,
}

#[cfg(feature = "redline")]
impl Builder_Replace_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if *slot == *(*this).old_node {
            *slot = *(*this).new_node;
            *(*this).replaced = true;
        }
    }
}

#[cfg(feature = "redline")]
impl Builder {
    /// Replaces a single-statement body (if/loop body) by a block so that more
    /// statements can be inserted next to it. Returns the slot of the original
    /// statement inside the new block.
    pub unsafe fn Blockify(this: *mut Self, statement: *mut Statement) -> Builder_Slot {
        let block = Node::As::<BlockStatement, { BlockStatement::kKind }>(statement as *mut Node);
        if !block.is_null() {
            return Builder_Slot { list: &raw mut (*block).body, index: 0, owner: &raw mut (*block).base.base };
        }
        let existing = Self::SlotOf(this, statement);
        if Builder_Slot::valid(&raw const existing) {
            return existing;
        }
        let block: *mut BlockStatement = {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            Block((*this).tree_, {
                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Statement> {
                        __begin_: {
                            t_2 = [statement];
                            &raw const t_2
                        } as *const *mut Statement,
                        __size_: 1,
                    },
                );
                t_1.live()
            })
        };
        (*block).base.base.start = (*statement).base.start;
        (*block).base.base.end = (*statement).base.end;
        if !Self::Replace(this, statement as *mut Node, &raw mut (*block).base.base) {
            return Builder_Slot {
                list: std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                index: 0,
                owner: std::ptr::null_mut::<Node>(),
            };
        }
        Builder_Slot { list: &raw mut (*block).body, index: 0, owner: &raw mut (*block).base.base }
    }

    // --- member lists ------------------------------------------------------------

    /// Every position in class bodies and object literals.
    pub unsafe fn MemberSlots(ret: *mut vector_MemberSlot, this: *mut Self) {
        *ret = vector_MemberSlot::new();
        let _slots = rt::guard(ret);
        fast_Walk_Node_ptr_Lambda_ref_752_4096d::<Builder_MemberSlots_Lambda>(
            Tree::root((*this).tree_) as *mut Node,
            &mut Builder_MemberSlots_Lambda { slots: ret },
        );
        core::mem::forget(_slots);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_MemberSlots_Lambda {
    pub slots: *mut vector_MemberSlot,
}

#[cfg(feature = "redline")]
impl Builder_MemberSlots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        let body = Node::As::<ClassBody, { ClassBody::kKind }>(node);
        let size: usize = if !body.is_null() {
            __Cr_vector_Node_ptr_bfb49::size(&raw const (*body).members)
        } else {
            let object = Node::As::<ObjectExpression, { ObjectExpression::kKind }>(node);
            if !object.is_null() {
                __Cr_vector_Node_ptr_bfb49::size(&raw const (*object).properties)
            } else {
                return true;
            }
        };
        let mut i: usize = 0;
        while i <= size {
            vector_MemberSlot::__Cr_push_back_T_780bf((*this).slots, Builder_MemberSlot { owner: node, index: i });
            i = i.wrapping_add(1);
        }
        true
    }
}

#[cfg(feature = "redline")]
impl Builder {
    /// Inserts `member` (a class element, or a property of an object literal)
    /// at `slot` and invalidates analyses.
    pub unsafe fn InsertMember(this: *mut Self, slot: *const Builder_MemberSlot, member: *mut Node) {
        let list: *mut __Cr_vector_Node_ptr_bfb49 = if (*(*slot).owner).Is::<{ ClassBody::kKind }>() {
            &raw mut (*Node::Cast::<ClassBody>((*slot).owner)).members
        } else {
            &raw mut (*Node::Cast::<ObjectExpression>((*slot).owner)).properties
        };
        // The new member sees what its predecessor sees.
        let position: i32 = if (*slot).index > 0 {
            (**__Cr_vector_Node_ptr_bfb49::op_index(list, (*slot).index.wrapping_sub(1))).end
        } else {
            (*(*slot).owner).start
        };
        Anchor(member, if position < 0 { 0 } else { position });
        __Cr_vector_Node_ptr_bfb49::__Cr_insert_T_T_d1c23(
            list,
            __wrap_iter::<*const *mut Node>::new_T_56(
                __Cr_vector_Node_ptr_bfb49::begin(list).__Cr_op_add_isize_const_972f5((*slot).index as isize),
            ),
            &raw const member,
        );
        Self::Invalidate(this);
    }

    // --- node queries ---------------------------------------------------------

    // --- node queries ------------------------------------------------------------

    pub unsafe fn Collect(
        ret: *mut __Cr_vector_Node_ptr_bfb49,
        this: *mut Self,
        pred: *const __Cr_function_8eaa9<*mut Node>,
    ) {
        *ret = __Cr_vector_Node_ptr_bfb49::new();
        let _result = rt::guard(ret);
        fast_Walk_Node_ptr_Lambda_ref_752_93e71::<Builder_Collect_Lambda>(
            Tree::root((*this).tree_) as *mut Node,
            &mut Builder_Collect_Lambda { pred, result: ret },
        );
        core::mem::forget(_result);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_Collect_Lambda {
    pub pred: *const __Cr_function_8eaa9<*mut Node>,
    pub result: *mut __Cr_vector_Node_ptr_bfb49,
}

#[cfg(feature = "redline")]
impl Builder_Collect_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        if <__Cr_function_8eaa9<*mut Node>>::__Cr_call_T_const_a7ced((*this).pred, node) {
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_7444b((*this).result, node);
        }
        true
    }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn RandomNode(this: *mut Self, pred: *const __Cr_function_8eaa9<*mut Node>) -> *mut Node {
        rt::local!(nodes, __Cr_vector_Node_ptr_bfb49);
        Self::Collect(nodes, this, pred);
        let _nodes = rt::guard(nodes);
        if __Cr_vector_Node_ptr_bfb49::empty(nodes) {
            return std::ptr::null_mut::<Node>();
        }
        *Random::Pick_83::<*mut Node>((*this).rng_, nodes)
    }
}

#[cfg(feature = "redline")]
pub unsafe fn IsPatternKind(kind: NodeKind) -> bool {
    kind == node_kind::kObjectPattern
        || kind == node_kind::kArrayPattern
        || kind == node_kind::kAssignmentPattern
        || kind == node_kind::kRestElement
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn RoleOf(this: *mut Self, node: *mut Node) -> ExpressionRole {
        if !(*node).IsExpression() {
            return expression_role::kNotReplaceable;
        }
        let parent = Self::ParentOf(this, node);
        if parent.is_null() {
            return expression_role::kNotReplaceable;
        }
        if (*node).kind == node_kind::kSuper
            || (*node).kind == node_kind::kPrivateIdentifier
            || IsPatternKind((*node).kind)
        {
            return expression_role::kNotReplaceable;
        }
        // `{...x}`: the entry must stay a spread (or a property); its argument is
        // the replaceable part.
        if (*node).kind == node_kind::kSpreadElement && (*parent).kind == node_kind::kObjectExpression {
            return expression_role::kNotReplaceable;
        }
        match (*parent).kind {
            node_kind::kAssignmentExpression => {
                if (*Node::Cast::<AssignmentExpression>(parent)).left as *mut Node == node {
                    return if (*node).kind == node_kind::kIdentifier || (*node).kind == node_kind::kMemberExpression {
                        expression_role::kTarget
                    } else {
                        expression_role::kNotReplaceable
                    };
                }
                expression_role::kValue
            }
            node_kind::kUpdateExpression => expression_role::kTarget,
            node_kind::kForInStatement => {
                if (*Node::Cast::<ForInStatement>(parent)).left == node {
                    return expression_role::kTarget;
                }
                expression_role::kValue
            }
            node_kind::kForOfStatement => {
                if (*Node::Cast::<ForOfStatement>(parent)).left == node {
                    return expression_role::kTarget;
                }
                expression_role::kValue
            }
            node_kind::kMemberExpression => {
                let m = Node::Cast::<MemberExpression>(parent);
                if (*m).property as *mut Node == node && !(*m).computed {
                    return expression_role::kNotReplaceable;
                }
                if (*m).object as *mut Node == node && (*node).kind == node_kind::kSuper {
                    return expression_role::kNotReplaceable;
                }
                expression_role::kValue
            }
            node_kind::kProperty => {
                let p = Node::Cast::<Property>(parent);
                if (*p).key as *mut Node == node && !(*p).computed {
                    return expression_role::kNotReplaceable;
                }
                if (*p).value as *mut Node == node && ((*p).method || (*p).property_kind != property_kind::kInit) {
                    return expression_role::kNotReplaceable;
                }
                // Patterns: the value is a binding/assignment target.
                let grandparent = Self::ParentOf(this, parent);
                if !grandparent.is_null()
                    && (*grandparent).kind == node_kind::kObjectPattern
                    && (*p).value as *mut Node == node
                {
                    return expression_role::kNotReplaceable;
                }
                expression_role::kValue
            }
            node_kind::kMethodDefinition | node_kind::kPropertyDefinition => {
                let key: *mut Expression = if (*parent).kind == node_kind::kMethodDefinition {
                    (*Node::Cast::<MethodDefinition>(parent)).key
                } else {
                    (*Node::Cast::<PropertyDefinition>(parent)).key
                };
                let computed: bool = if (*parent).kind == node_kind::kMethodDefinition {
                    (*Node::Cast::<MethodDefinition>(parent)).computed
                } else {
                    (*Node::Cast::<PropertyDefinition>(parent)).computed
                };
                if key as *mut Node == node && !computed {
                    return expression_role::kNotReplaceable;
                }
                if (*parent).kind == node_kind::kMethodDefinition && key as *mut Node != node {
                    // the method function
                    return expression_role::kNotReplaceable;
                }
                expression_role::kValue
            }
            node_kind::kVariableDeclarator => {
                if (*Node::Cast::<VariableDeclarator>(parent)).target as *mut Node == node {
                    return expression_role::kNotReplaceable;
                }
                expression_role::kValue
            }
            node_kind::kFunctionDeclaration | node_kind::kFunctionExpression | node_kind::kArrowFunctionExpression => {
                let fn_ = fast_AsFunctionData_Node_ptr_f1f4a(parent) as *const FunctionData;
                if &raw mut (*(*fn_).name).base.base == node {
                    return expression_role::kNotReplaceable;
                }
                for param in rt::values(
                    __Cr_vector_Expression_ptr_1a37f::begin_const(&raw const (*fn_).params).__i_,
                    __Cr_vector_Expression_ptr_1a37f::end_const(&raw const (*fn_).params).__i_,
                ) {
                    if param as *mut Node == node {
                        return expression_role::kNotReplaceable;
                    }
                }
                // concise arrow body
                expression_role::kValue
            }
            node_kind::kClassDeclaration | node_kind::kClassExpression => {
                if &raw mut (*(*fast_AsClassData_Node_ptr_755c8(parent)).name).base.base == node {
                    return expression_role::kNotReplaceable;
                }
                // heritage
                expression_role::kValue
            }
            // the parameter
            node_kind::kLabeledStatement
            | node_kind::kBreakStatement
            | node_kind::kContinueStatement
            | node_kind::kCatchClause => expression_role::kNotReplaceable,
            node_kind::kTaggedTemplateExpression => {
                if &raw mut (*(*Node::Cast::<TaggedTemplateExpression>(parent)).quasi).base.base == node {
                    return expression_role::kNotReplaceable;
                }
                expression_role::kValue
            }
            node_kind::kChainExpression
            | node_kind::kObjectPattern
            | node_kind::kArrayPattern
            | node_kind::kRestElement => expression_role::kNotReplaceable,
            node_kind::kAssignmentPattern => {
                if (*Node::Cast::<AssignmentPattern>(parent)).left as *mut Node == node {
                    return expression_role::kNotReplaceable;
                }
                expression_role::kValue
            }
            node_kind::kCallExpression => {
                if (*Node::Cast::<CallExpression>(parent)).callee as *mut Node == node
                    && (*node).kind == node_kind::kSuper
                {
                    return expression_role::kNotReplaceable;
                }
                expression_role::kValue
            }
            // `#x in obj` has a PrivateIdentifier on the left (handled above).
            _ => expression_role::kValue,
        }
    }

    /// Expression nodes in value position (see ExpressionRole).
    pub unsafe fn ValueExpressions(ret: *mut __Cr_vector_Expression_ptr_1a37f, this: *mut Self) {
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _result = rt::guard(ret);
        fast_Walk_Node_ptr_Lambda_ref_752_96783::<Builder_ValueExpressions_Lambda>(
            Tree::root((*this).tree_) as *mut Node,
            &mut Builder_ValueExpressions_Lambda { this_: this, result: ret },
        );
        core::mem::forget(_result);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_ValueExpressions_Lambda {
    pub this_: *mut Builder,
    pub result: *mut __Cr_vector_Expression_ptr_1a37f,
}

#[cfg(feature = "redline")]
impl Builder_ValueExpressions_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        if (*node).IsExpression() && Builder::RoleOf((*this).this_, node) == expression_role::kValue {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf((*this).result, Node::Cast::<Expression>(node));
        }
        true
    }
}

#[cfg(feature = "redline")]
impl Builder {
    /// The nearest enclosing statement of `node`.
    pub unsafe fn EnclosingStatement(this: *mut Self, node: *mut Node) -> *mut Statement {
        let mut n = node;
        while !n.is_null() {
            if (*n).IsStatement() {
                return Node::Cast::<Statement>(n);
            }
            n = Self::ParentOf(this, n);
        }
        std::ptr::null_mut::<Statement>()
    }

    /// The nearest enclosing function-like node, or nullptr at the top level.
    pub unsafe fn EnclosingFunction(this: *mut Self, node: *mut Node) -> *mut Node {
        let mut n = Self::ParentOf(this, node);
        while !n.is_null() {
            if Node::IsFunction(n) {
                return n;
            }
            n = Self::ParentOf(this, n);
        }
        std::ptr::null_mut::<Node>()
    }
}

// --- context -----------------------------------------------------------------

#[cfg(feature = "redline")]
pub unsafe fn IsLoopKind(kind: NodeKind) -> bool {
    kind == node_kind::kForStatement
        || kind == node_kind::kWhileStatement
        || kind == node_kind::kDoWhileStatement
        || kind == node_kind::kForInStatement
        || kind == node_kind::kForOfStatement
}

/// Adds the private names that `body` declares to `names`, unless an inner
/// class declares the same name. A getter and a setter of one name make one
/// entry that code can read and write. `outer` marks the names of a class
/// that is not the innermost one.
#[cfg(feature = "redline")]
pub unsafe fn AddPrivateNames(body: *const ClassBody, outer: bool, names: *mut vector_PrivateName) {
    let inner = vector_PrivateName::size(names);
    let mut begin_1 = __Cr_vector_Node_ptr_bfb49::begin_const(&raw const (*body).members);
    let end_1 = __Cr_vector_Node_ptr_bfb49::end_const(&raw const (*body).members);
    while !__Cr_op_eq_T_T_1f82b::<*mut Node>(begin_1, end_1) {
        'next: {
            let member = *begin_1.op_deref() as *const Node;
            let mut key: *const Expression = std::ptr::null::<Expression>();
            let mut entry = PrivateName::new();
            entry.outer = outer;
            let field = Node::As_const::<PropertyDefinition, { PropertyDefinition::kKind }>(member);
            if !field.is_null() {
                key = (*field).key;
                entry.is_static = (*field).is_static;
            } else {
                let method = Node::As_const::<MethodDefinition, { MethodDefinition::kKind }>(member);
                if !method.is_null() {
                    key = (*method).key;
                    entry.is_static = (*method).is_static;
                    entry.readable = (*method).method_kind != method_kind::kSet;
                    entry.writable = (*method).method_kind == method_kind::kSet;
                    entry.callable = (*method).method_kind == method_kind::kMethod;
                }
            }
            let id: *const PrivateIdentifier = if !key.is_null() {
                Node::As_const::<PrivateIdentifier, { PrivateIdentifier::kKind }>(key as *const Node)
            } else {
                std::ptr::null::<PrivateIdentifier>()
            };
            if id.is_null() {
                break 'next;
            }
            entry.name = (*id).name;
            let same = find_if_307e(
                vector_PrivateName::begin(names),
                vector_PrivateName::end(names),
                AddPrivateNames_Lambda { entry: &raw mut entry },
            );
            if __Cr_op_eq_T_T_bc68b::<PrivateName>(same, vector_PrivateName::end(names)) {
                vector_PrivateName::__Cr_push_back_T_e0fab(names, &raw const entry);
            } else if __Cr_op_sub_T_T_218_cf9af::<PrivateName>(same, vector_PrivateName::begin(names)) as usize >= inner
            {
                // The other accessor of a pair.
                (*same.op_arrow()).readable = (*same.op_arrow()).readable || entry.readable;
                (*same.op_arrow()).writable = (*same.op_arrow()).writable || entry.writable;
            }
        }
        __wrap_iter::<*const *mut Node>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddPrivateNames_Lambda {
    pub entry: *mut PrivateName,
}

impl AddPrivateNames_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, other: *const PrivateName) -> bool {
        op_eq_i8_char_traits_i8_1((*other).name, (*(*this).entry).name)
    }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn ContextAt(ret: *mut Builder_Context, this: *mut Self, node: *mut Node) {
        *ret = Builder_Context::new();
        let _c = rt::guard(ret);
        // Any function (arrows included) ends the reach of enclosing loops,
        // switches and labels and fixes return/await/yield/strictness.
        let mut code_boundary = false;
        // A non-arrow function, field initializer or static block fixes
        // this/super/arguments.
        let mut this_boundary = false;
        let mut class_resolved = false;
        let mut inner_class_seen = false;
        let mut child: *mut Node = std::ptr::null_mut::<Node>();
        let mut n = node;
        while !n.is_null() {
            match (*n).kind {
                node_kind::kProgram => {
                    if !code_boundary {
                        (*ret).strict = (*ret).strict || (*Node::Cast::<Program>(n)).strict;
                    }
                }
                node_kind::kForStatement
                | node_kind::kWhileStatement
                | node_kind::kDoWhileStatement
                | node_kind::kForInStatement
                | node_kind::kForOfStatement => {
                    if !code_boundary && n != node {
                        (*ret).in_loop = true;
                    }
                }
                node_kind::kSwitchStatement => {
                    if !code_boundary && n != node {
                        (*ret).in_switch = true;
                    }
                }
                node_kind::kLabeledStatement => {
                    if !code_boundary && n != node {
                        let labeled = Node::Cast::<LabeledStatement>(n);
                        vector_string_view::__Cr_push_back_T_7444b(&raw mut (*ret).labels, (*(*labeled).label).name);
                        if !(*labeled).body.is_null()
                            && (*labeled).body as *mut Node == child
                            && IsLoopKind((*(*labeled).body).base.kind)
                        {
                            vector_string_view::__Cr_push_back_T_7444b(
                                &raw mut (*ret).loop_labels,
                                (*(*labeled).label).name,
                            );
                        }
                    }
                }
                node_kind::kFunctionDeclaration
                | node_kind::kFunctionExpression
                | node_kind::kArrowFunctionExpression => 'switch: {
                    if n == node {
                        break 'switch;
                    }
                    let fn_ = fast_AsFunctionData_Node_ptr_f1f4a(n) as *const FunctionData;
                    // Code in the parameter list or body of the function.
                    if !code_boundary {
                        (*ret).in_function = true;
                        (*ret).in_async = (*fn_).is_async;
                        (*ret).in_generator = (*fn_).is_generator;
                        (*ret).strict = (*ret).strict || (*fn_).strict;
                        code_boundary = true;
                    }
                    if !this_boundary && !(*fn_).is_arrow {
                        this_boundary = true;
                        (*ret).has_arguments = true;
                        let parent = Self::ParentOf(this, n);
                        if !parent.is_null() {
                            let m = Node::As::<MethodDefinition, { MethodDefinition::kKind }>(parent);
                            if !m.is_null() {
                                if (*m).value as *mut Node == n {
                                    (*ret).in_method = true;
                                    (*ret).in_constructor = (*m).method_kind == method_kind::kConstructor;
                                    (*ret).static_member = (*m).is_static;
                                    (*ret).class_this = true;
                                }
                            } else {
                                let p = Node::As::<Property, { Property::kKind }>(parent);
                                if !p.is_null() {
                                    if (*p).value as *mut Node == n
                                        && ((*p).method || (*p).property_kind != property_kind::kInit)
                                    {
                                        (*ret).in_method = true; // object literal methods have super too
                                        class_resolved = true;
                                    }
                                }
                            }
                        }
                        if !(*ret).in_method {
                            class_resolved = true;
                        }
                    }
                }
                node_kind::kPropertyDefinition => {
                    if !code_boundary && child == (*Node::Cast::<PropertyDefinition>(n)).value as *mut Node {
                        (*ret).in_class_field = true;
                        (*ret).in_method = true; // super.x is allowed in field initializers
                        (*ret).strict = true;
                        (*ret).in_function = false;
                        (*ret).static_member = (*Node::Cast::<PropertyDefinition>(n)).is_static;
                        (*ret).class_this = true;
                        code_boundary = true;
                        this_boundary = true;
                    }
                }
                node_kind::kStaticBlock => {
                    if !code_boundary {
                        (*ret).in_static_block = true;
                        (*ret).in_method = true;
                        (*ret).strict = true;
                        (*ret).static_member = true;
                        (*ret).class_this = true;
                        code_boundary = true;
                        this_boundary = true;
                    }
                }
                node_kind::kClassBody => {
                    (*ret).strict = true; // class bodies are strict, nested functions too
                    AddPrivateNames(Node::Cast::<ClassBody>(n), inner_class_seen, &raw mut (*ret).private_names);
                    inner_class_seen = true;
                }
                node_kind::kClassDeclaration | node_kind::kClassExpression => {
                    (*ret).strict = true;
                    if (*ret).in_method && !class_resolved {
                        (*ret).has_super_class = !(*fast_AsClassData_Node_ptr_755c8(n)).super_class.is_null();
                        class_resolved = true;
                    }
                }
                _ => {}
            }
            child = n;
            n = Self::ParentOf(this, n);
        }
        core::mem::forget(_c);
    }

    pub unsafe fn ContextAtSlot(ret: *mut Builder_Context, this: *mut Self, slot: *const Builder_Slot) {
        // A statement list owner (block, case, static block, program) adds no
        // context of its own except: a block that is a loop/switch body is
        // inside that loop/switch, and ContextAt() deliberately ignores the
        // node's own loop markers.
        Self::ContextAt(ret, this, (*slot).owner);
        let _c = rt::guard(ret);
        if (*(*slot).owner).kind == node_kind::kSwitchCase {
            (*ret).in_switch = true;
        }
        if (*(*slot).owner).kind == node_kind::kStaticBlock {
            (*ret).in_static_block = true;
            (*ret).in_method = true;
            (*ret).strict = true;
            (*ret).static_member = true;
            (*ret).class_this = true;
            (*ret).in_function = false;
            (*ret).in_loop = false;
            (*ret).in_switch = false;
            vector_string_view::__Cr_clear_b473f(&raw mut (*ret).labels);
            vector_string_view::__Cr_clear_b473f(&raw mut (*ret).loop_labels);
        }
        let parent = Self::ParentOf(this, (*slot).owner);
        if !parent.is_null() && IsLoopKind((*parent).kind) {
            (*ret).in_loop = true;
        }
        core::mem::forget(_c);
    }
}

// --- variables ---------------------------------------------------------------

/// The type of the instances of a constructor of the typed model that is a
/// property of a namespace (`Temporal.PlainDate`, `Intl.Locale`), or kUnknown.
pub unsafe fn NamespacedConstructorType(
    ns: basic_string_view<i8, char_traits_i8>,
    name: basic_string_view<i8, char_traits_i8>,
) -> JsType {
    if op_eq_i8_char_traits_i8_1(
        ns,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Intl".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ) {
        return if op_eq_i8_char_traits_i8_1(
            name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Locale".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ) {
            js_type::kIntlLocale
        } else {
            js_type::kUnknown
        };
    }
    if !op_eq_i8_char_traits_i8_1(
        ns,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Temporal".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        return js_type::kUnknown;
    }
    for entry in rt::each_in(NamespacedConstructorType_kTemporal.p()) {
        if op_eq_i8_char_traits_i8_1((*entry).name, name) {
            return (*entry).type_;
        }
    }
    js_type::kUnknown
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespacedConstructorType_Struct {
    pub name: basic_string_view<i8, char_traits_i8>,
    pub type_: JsType,
}

pub static NamespacedConstructorType_kTemporal: rt::Const<[NamespacedConstructorType_Struct; 8]> = rt::Const::new([
    NamespacedConstructorType_Struct {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Instant".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        type_: js_type::kTemporalInstant,
    },
    NamespacedConstructorType_Struct {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"Duration".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        type_: js_type::kTemporalDuration,
    },
    NamespacedConstructorType_Struct {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"PlainDate".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        type_: js_type::kTemporalPlainDate,
    },
    NamespacedConstructorType_Struct {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"PlainTime".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        type_: js_type::kTemporalPlainTime,
    },
    NamespacedConstructorType_Struct {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"PlainDateTime".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        type_: js_type::kTemporalPlainDateTime,
    },
    NamespacedConstructorType_Struct {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"PlainYearMonth".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
        type_: js_type::kTemporalPlainYearMonth,
    },
    NamespacedConstructorType_Struct {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"PlainMonthDay".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        type_: js_type::kTemporalPlainMonthDay,
    },
    NamespacedConstructorType_Struct {
        name: basic_string_view::<i8, char_traits_i8> {
            __data_: c"ZonedDateTime".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        type_: js_type::kTemporalZonedDateTime,
    },
]);

/// `Ns.Name` as two identifiers, or false.
#[cfg(feature = "redline")]
pub unsafe fn NamespacePath(
    e: *const Expression,
    ns: *mut basic_string_view<i8, char_traits_i8>,
    name: *mut basic_string_view<i8, char_traits_i8>,
) -> bool {
    let member = Node::As_const::<MemberExpression, { MemberExpression::kKind }>(e as *const Node);
    if member.is_null() || (*member).computed {
        return false;
    }
    let object = Node::As::<Identifier, { Identifier::kKind }>((*member).object as *mut Node);
    let property = Node::As::<Identifier, { Identifier::kKind }>((*member).property as *mut Node);
    if object.is_null() || property.is_null() {
        return false;
    }
    *ns = (*object).name;
    *name = (*property).name;
    true
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn GuessType_Expression_ptr(e: *const Expression) -> JsType {
        if e.is_null() {
            return js_type::kUnknown;
        }
        match (*e).base.kind {
            node_kind::kNumericLiteral => js_type::kNumber,
            node_kind::kStringLiteral | node_kind::kTemplateLiteral => js_type::kString,
            node_kind::kBooleanLiteral => js_type::kBoolean,
            node_kind::kBigIntLiteral => js_type::kBigInt,
            node_kind::kNullLiteral => js_type::kNullish,
            node_kind::kRegExpLiteral => js_type::kRegExp,
            node_kind::kArrayExpression => js_type::kArray,
            node_kind::kObjectExpression => js_type::kObject,
            node_kind::kFunctionExpression | node_kind::kArrowFunctionExpression => js_type::kFunction,
            node_kind::kClassExpression => js_type::kClass,
            node_kind::kIdentifier => {
                let mut name = (*Node::Cast_const::<Identifier>(e as *const Node)).name;
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"undefined".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kNullish;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"NaN".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                ) || op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Infinity".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kNumber;
                }
                js_type::kUnknown
            }
            node_kind::kUnaryExpression => {
                let u = Node::Cast_const::<UnaryExpression>(e as *const Node);
                match (*u).op {
                    unary_op::kNot | unary_op::kDelete => return js_type::kBoolean,
                    unary_op::kTypeof => return js_type::kString,
                    unary_op::kVoid => return js_type::kNullish,
                    unary_op::kMinus | unary_op::kPlus | unary_op::kBitNot => {
                        return if (*u).op == unary_op::kPlus {
                            js_type::kNumber
                        } else if Self::GuessType_Expression_ptr((*u).argument) == js_type::kBigInt {
                            js_type::kBigInt
                        } else {
                            js_type::kNumber
                        };
                    }
                    _ => {}
                }
                js_type::kUnknown
            }
            node_kind::kUpdateExpression => js_type::kNumber,
            node_kind::kBinaryExpression => {
                let b = Node::Cast_const::<BinaryExpression>(e as *const Node);
                match (*b).op {
                    binary_op::kEq
                    | binary_op::kNotEq
                    | binary_op::kStrictEq
                    | binary_op::kStrictNotEq
                    | binary_op::kLessThan
                    | binary_op::kLessThanEq
                    | binary_op::kGreaterThan
                    | binary_op::kGreaterThanEq
                    | binary_op::kIn
                    | binary_op::kInstanceof => js_type::kBoolean,
                    binary_op::kAdd => {
                        let l = Self::GuessType_Expression_ptr((*b).left);
                        let r = Self::GuessType_Expression_ptr((*b).right);
                        if l == js_type::kString || r == js_type::kString {
                            return js_type::kString;
                        }
                        if l == js_type::kNumber && r == js_type::kNumber {
                            return js_type::kNumber;
                        }
                        if l == js_type::kBigInt && r == js_type::kBigInt {
                            return js_type::kBigInt;
                        }
                        js_type::kUnknown
                    }
                    _ => {
                        if Self::GuessType_Expression_ptr((*b).left) == js_type::kBigInt {
                            js_type::kBigInt
                        } else {
                            js_type::kNumber
                        }
                    }
                }
            }
            node_kind::kLogicalExpression => {
                let l = Node::Cast_const::<LogicalExpression>(e as *const Node);
                let a = Self::GuessType_Expression_ptr((*l).left);
                let b = Self::GuessType_Expression_ptr((*l).right);
                if a == b { a } else { js_type::kUnknown }
            }
            node_kind::kConditionalExpression => {
                let c = Node::Cast_const::<ConditionalExpression>(e as *const Node);
                let a = Self::GuessType_Expression_ptr((*c).consequent);
                let b = Self::GuessType_Expression_ptr((*c).alternate);
                if a == b { a } else { js_type::kUnknown }
            }
            node_kind::kAssignmentExpression => {
                Self::GuessType_Expression_ptr((*Node::Cast_const::<AssignmentExpression>(e as *const Node)).right)
            }
            node_kind::kSequenceExpression => {
                let s = Node::Cast_const::<SequenceExpression>(e as *const Node);
                if __Cr_vector_Expression_ptr_1a37f::empty(&raw const (*s).expressions) {
                    js_type::kUnknown
                } else {
                    Self::GuessType_Expression_ptr(*__Cr_vector_Expression_ptr_1a37f::back_const(
                        &raw const (*s).expressions,
                    ))
                }
            }
            node_kind::kAwaitExpression => js_type::kUnknown,
            node_kind::kNewExpression => {
                let n = Node::Cast_const::<NewExpression>(e as *const Node);
                let callee = Node::As::<Identifier, { Identifier::kKind }>((*n).callee as *mut Node);
                if callee.is_null() {
                    let mut ns = basic_string_view::<i8, char_traits_i8>::new();
                    let mut member = basic_string_view::<i8, char_traits_i8>::new();
                    if NamespacePath((*n).callee, &raw mut ns, &raw mut member) {
                        let type_ = NamespacedConstructorType(ns, member);
                        if type_ != js_type::kUnknown {
                            return type_;
                        }
                    }
                    return js_type::kObject;
                }
                let mut name = (*callee).name;
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Array".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kArray;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Map".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kMap;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Set".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kSet;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"WeakMap".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kWeakMap;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"WeakSet".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kWeakSet;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"WeakRef".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kWeakRef;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"FinalizationRegistry".as_ptr(),
                        __size_: 20,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kFinalizationRegistry;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"DisposableStack".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kDisposableStack;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"AsyncDisposableStack".as_ptr(),
                        __size_: 20,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kAsyncDisposableStack;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"DataView".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kDataView;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Promise".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kPromise;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"RegExp".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kRegExp;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Date".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kDate;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"ArrayBuffer".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kArrayBuffer;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"SharedArrayBuffer".as_ptr(),
                        __size_: 17,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kSharedArrayBuffer;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"String".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kObject;
                }
                if op_eq_i8_char_traits_i8_1(
                    name,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Number".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return js_type::kObject;
                }
                if name.size() > 5 && name.ends_with(c"Array".as_ptr()) {
                    // Uint8Array, Float64Array, ...
                    return js_type::kTypedArray;
                }
                if name.size() > 5 && name.ends_with(c"Error".as_ptr()) {
                    return js_type::kError;
                }
                js_type::kObject
            }
            node_kind::kCallExpression => {
                let c = Node::Cast_const::<CallExpression>(e as *const Node);
                let callee = Node::As::<Identifier, { Identifier::kKind }>((*c).callee as *mut Node);
                if !callee.is_null() {
                    let mut name = (*callee).name;
                    if op_eq_i8_char_traits_i8_1(
                        name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"String".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kString;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Number".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) || op_eq_i8_char_traits_i8_1(
                        name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"parseInt".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) || op_eq_i8_char_traits_i8_1(
                        name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"parseFloat".as_ptr(),
                            __size_: 10,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kNumber;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Boolean".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kBoolean;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"BigInt".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kBigInt;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Symbol".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kSymbol;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Array".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kArray;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Object".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kObject;
                    }
                    return js_type::kUnknown;
                }
                let mut member = Node::As::<MemberExpression, { MemberExpression::kKind }>((*c).callee as *mut Node);
                if !member.is_null() {
                    let object = Node::As::<Identifier, { Identifier::kKind }>((*member).object as *mut Node);
                    let property = Node::As::<Identifier, { Identifier::kKind }>((*member).property as *mut Node);
                    if !property.is_null() && !(*member).computed && object.is_null() {
                        // Static factories of namespaced types: Temporal.PlainDate.from(..),
                        // Temporal.Now.instant().
                        let mut ns = basic_string_view::<i8, char_traits_i8>::new();
                        let mut name = basic_string_view::<i8, char_traits_i8>::new();
                        if NamespacePath((*member).object, &raw mut ns, &raw mut name) {
                            if op_eq_i8_char_traits_i8_1(
                                ns,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"Temporal".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                            ) && op_eq_i8_char_traits_i8_1(
                                name,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"Now".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                            ) {
                                let p = (*property).name;
                                return if op_eq_i8_char_traits_i8_1(
                                    p,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"instant".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    js_type::kTemporalInstant
                                } else if op_eq_i8_char_traits_i8_1(
                                    p,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"plainDateISO".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    js_type::kTemporalPlainDate
                                } else if op_eq_i8_char_traits_i8_1(
                                    p,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"plainTimeISO".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    js_type::kTemporalPlainTime
                                } else if op_eq_i8_char_traits_i8_1(
                                    p,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"plainDateTimeISO".as_ptr(),
                                        __size_: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    js_type::kTemporalPlainDateTime
                                } else if op_eq_i8_char_traits_i8_1(
                                    p,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"zonedDateTimeISO".as_ptr(),
                                        __size_: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    js_type::kTemporalZonedDateTime
                                } else if op_eq_i8_char_traits_i8_1(
                                    p,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"timeZoneId".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    js_type::kString
                                } else {
                                    js_type::kUnknown
                                };
                            }
                            if !op_eq_i8_char_traits_i8_1(
                                (*property).name,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"compare".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                            ) {
                                let type_ = NamespacedConstructorType(ns, name);
                                if type_ != js_type::kUnknown {
                                    return type_;
                                }
                            }
                        }
                    }
                    if object.is_null() || property.is_null() || (*member).computed {
                        return js_type::kUnknown;
                    }
                    let o = (*object).name;
                    let p = (*property).name;
                    if op_eq_i8_char_traits_i8_1(
                        o,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Math".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kNumber;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        o,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"JSON".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return if op_eq_i8_char_traits_i8_1(
                            p,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"stringify".as_ptr(),
                                __size_: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            js_type::kString
                        } else {
                            js_type::kUnknown
                        };
                    }
                    if op_eq_i8_char_traits_i8_1(
                        o,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Object".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        if op_eq_i8_char_traits_i8_1(
                            p,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"keys".as_ptr(),
                                __size_: 4,
                                _of: std::marker::PhantomData,
                            },
                        ) || op_eq_i8_char_traits_i8_1(
                            p,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"values".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ) || op_eq_i8_char_traits_i8_1(
                            p,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"entries".as_ptr(),
                                __size_: 7,
                                _of: std::marker::PhantomData,
                            },
                        ) || op_eq_i8_char_traits_i8_1(
                            p,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"getOwnPropertyNames".as_ptr(),
                                __size_: 19,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            return js_type::kArray;
                        }
                        return js_type::kObject;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        o,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Array".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kArray;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        o,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"String".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kString;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        o,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Number".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kNumber;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        o,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Reflect".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) && op_eq_i8_char_traits_i8_1(
                        p,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"ownKeys".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kArray;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        o,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Promise".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return js_type::kPromise;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        o,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Iterator".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) && !op_eq_i8_char_traits_i8_1(
                        p,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"prototype".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        // Iterator.from, concat, zip, zipKeyed
                        return js_type::kIterator;
                    }
                    if op_eq_i8_char_traits_i8_1(
                        p,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"keys".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) || op_eq_i8_char_traits_i8_1(
                        p,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"values".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) || op_eq_i8_char_traits_i8_1(
                        p,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"entries".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) || op_eq_i8_char_traits_i8_1(
                        p,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"matchAll".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        // Arrays, typed arrays, maps, sets and strings return iterators.
                        return js_type::kIterator;
                    }
                    return js_type::kUnknown;
                }
                js_type::kUnknown
            }
            _ => js_type::kUnknown,
        }
    }

    pub unsafe fn GuessType(this: *mut Self, binding: *const Binding) -> JsType {
        match (*binding).kind {
            binding_kind::kFunction | binding_kind::kFunctionName => return js_type::kFunction,
            binding_kind::kClass | binding_kind::kClassName => return js_type::kClass,
            binding_kind::kCatchParameter => return js_type::kError,
            binding_kind::kImplicit => {
                // arguments
                return js_type::kObject;
            }
            binding_kind::kParameter => return js_type::kUnknown,
            _ => {}
        }
        if (*binding).declaration.is_null() {
            return js_type::kUnknown;
        }
        let declarator = Node::As::<VariableDeclarator, { VariableDeclarator::kKind }>((*binding).declaration);
        if !declarator.is_null() {
            if (*declarator).target != (*binding).identifier as *mut Expression {
                return js_type::kUnknown;
            }
            return Self::GuessType_Expression_ptr((*declarator).init);
        }
        js_type::kUnknown
    }

    pub unsafe fn ToVariable(this: *mut Self, binding: *mut Binding) -> Variable {
        let mut v = Variable::new();
        v.name = (*binding).name;
        v.binding = binding;
        v.type_ = Self::GuessType(this, binding);
        v.is_constant = Binding::is_constant(binding);
        v
    }

    // --- variables ------------------------------------------------------------

    /// Bindings visible at `node`, innermost first, with type guesses.
    pub unsafe fn VisibleAt(ret: *mut vector_Variable, this: *mut Self, node: *mut Node) {
        *ret = vector_Variable::new();
        let _result = rt::guard(ret);
        {
            rt::local!(range_1, vector_Binding_ptr);
            ScopeAnalysis::VisibleAt(range_1, Self::scopes(this), node, /* initialized_only= */ true);
            let _range_1 = rt::guard(range_1);
            for binding in rt::values(vector_Binding_ptr::begin(range_1).__i_, vector_Binding_ptr::end(range_1).__i_) {
                vector_Variable::__Cr_push_back_T_6da8b(ret, &mut Self::ToVariable(this, binding));
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn VisibleAtSlot(ret: *mut vector_Variable, this: *mut Self, slot: *const Builder_Slot) {
        // The analysis renumbers positions; compute the slot position afterwards.
        let analysis = Self::scopes(this);
        let mut position: i32 = 0;
        Self::AnchorNodeFor(this, slot, &raw mut position);
        *ret = vector_Variable::new();
        let _result = rt::guard(ret);
        {
            rt::local!(range_1, vector_Binding_ptr);
            ScopeAnalysis::VisibleIn(range_1, analysis, (*slot).owner, position, /* initialized_only= */ true);
            let _range_1 = rt::guard(range_1);
            for binding in rt::values(vector_Binding_ptr::begin(range_1).__i_, vector_Binding_ptr::end(range_1).__i_) {
                vector_Variable::__Cr_push_back_T_6da8b(ret, &mut Self::ToVariable(this, binding));
            }
        }
        core::mem::forget(_result);
    }

    /// Bindings that are declared (only) inside `nodes` and referenced outside
    /// them: removing the nodes, or moving them into a block, would turn those
    /// references into ReferenceErrors. With `block_scoped_only`, `var`
    /// bindings are ignored (they stay visible when hoisted out of a block
    /// that is not a function).
    pub unsafe fn EscapingBindings(
        ret: *mut vector_Binding_ptr,
        this: *mut Self,
        nodes: *const __Cr_vector_Node_ptr_bfb49,
        mut block_scoped_only: bool,
    ) {
        let analysis = Self::scopes(this); // renumbers positions first
        let mut inside = Builder_EscapingBindings_Lambda_1162 { nodes };
        *ret = vector_Binding_ptr::new();
        let _result = rt::guard(ret);
        let mut seen = flat_hash_set_Binding_ptr_Hash_6e52::absl_new_5aaa5();
        let _seen = rt::guard(&raw mut seen);
        for root in rt::values(
            __Cr_vector_Node_ptr_bfb49::begin_const(nodes).__i_,
            __Cr_vector_Node_ptr_bfb49::end_const(nodes).__i_,
        ) {
            fast_Walk_Node_ptr_Lambda_ref_752_04ae7::<Builder_EscapingBindings_Lambda_1173>(
                root,
                &mut Builder_EscapingBindings_Lambda_1173 {
                    analysis,
                    seen: &raw mut seen,
                    block_scoped_only: &raw mut block_scoped_only,
                    inside: &raw mut inside,
                    result: ret,
                },
            );
        }
        core::mem::forget(_result);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_EscapingBindings_Lambda_1162 {
    pub nodes: *const __Cr_vector_Node_ptr_bfb49,
}

#[cfg(feature = "redline")]
impl Builder_EscapingBindings_Lambda_1162 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *const Node) -> bool {
        let mut begin_1 = __Cr_vector_Node_ptr_bfb49::begin_const((*this).nodes);
        let end_1 = __Cr_vector_Node_ptr_bfb49::end_const((*this).nodes);
        while !__Cr_op_eq_T_T_1f82b::<*mut Node>(begin_1, end_1) {
            let root = *begin_1.op_deref() as *const Node;
            if (*root).start <= (*n).start && (*n).end <= (*root).end {
                return true;
            }
            __wrap_iter::<*const *mut Node>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        false
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_EscapingBindings_Lambda_1173 {
    pub analysis: *mut ScopeAnalysis,
    pub seen: *mut flat_hash_set_Binding_ptr_Hash_6e52,
    pub block_scoped_only: *mut bool,
    pub inside: *mut Builder_EscapingBindings_Lambda_1162,
    pub result: *mut vector_Binding_ptr,
}

#[cfg(feature = "redline")]
impl Builder_EscapingBindings_Lambda_1173 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::As::<Identifier, { Identifier::kKind }>(n);
        if id.is_null() || !ScopeAnalysis::IsDeclaration((*this).analysis, id) {
            return true;
        }
        let binding = ScopeAnalysis::BindingOf((*this).analysis, id);
        if binding.is_null()
            || !container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Binding>>::insert_Binding_ptr(
                (*this).seen as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<*mut Binding>>,
                binding,
            )
            .second
        {
            return true;
        }
        if *(*this).block_scoped_only && (*binding).kind == binding_kind::kVar {
            return true;
        }
        // Also declared elsewhere (`var x; ... var x;`): nothing is lost.
        for declaration in rt::values(
            __Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*binding).declarations).__i_,
            __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).declarations).__i_,
        ) {
            if !Builder_EscapingBindings_Lambda_1162::call((*this).inside, &raw const (*declaration).base.base) {
                return true;
            }
        }
        for reference in rt::values(
            __Cr_vector_Identifier_ptr_0287e::begin(&raw mut (*binding).references).__i_,
            __Cr_vector_Identifier_ptr_0287e::end(&raw mut (*binding).references).__i_,
        ) {
            if !Builder_EscapingBindings_Lambda_1162::call((*this).inside, &raw const (*reference).base.base) {
                vector_Binding_ptr::__Cr_push_back_T_7444b((*this).result, binding);
                break;
            }
        }
        true
    }
}

#[cfg(feature = "redline")]
impl Builder {
    /// Variables of (roughly) the given type among `candidates`.
    pub unsafe fn OfType(ret: *mut vector_Variable, candidates: *const vector_Variable, type_: JsType) {
        *ret = vector_Variable::new();
        let _result = rt::guard(ret);
        for v in rt::each(vector_Variable::begin_const(candidates).__i_, vector_Variable::end_const(candidates).__i_) {
            if (*v).type_ == type_ {
                vector_Variable::__Cr_push_back_T_e0fab(ret, v);
            }
        }
        core::mem::forget(_result);
    }
}

// --- facts about variables ---------------------------------------------------

/// The parameters of the function or class constructor that `binding`
/// declares, or nullptr if `binding` does not declare one.
#[cfg(feature = "redline")]
pub unsafe fn DeclaredParameters(binding: *const Binding) -> *const __Cr_vector_Expression_ptr_1a37f {
    let mut declaration = (*binding).declaration as *const Node;
    if declaration.is_null() {
        return std::ptr::null::<__Cr_vector_Expression_ptr_1a37f>();
    }
    let mut body: *const ClassBody = std::ptr::null::<ClassBody>();
    let declarator = Node::As_const::<VariableDeclarator, { VariableDeclarator::kKind }>(declaration);
    if !declarator.is_null() {
        if (*declarator).target != (*binding).identifier as *mut Expression || (*declarator).init.is_null() {
            return std::ptr::null::<__Cr_vector_Expression_ptr_1a37f>();
        }
        declaration = (*declarator).init as *const Node;
    }
    let fn_ = Node::As_const::<FunctionDeclaration, { FunctionDeclaration::kKind }>(declaration);
    if !fn_.is_null() {
        return &raw const (*fn_).base_FunctionData.params;
    }
    let fn_ = Node::As_const::<FunctionExpression, { FunctionExpression::kKind }>(declaration);
    if !fn_.is_null() {
        return &raw const (*fn_).base_FunctionData.params;
    }
    let fn_ = Node::As_const::<ArrowFunctionExpression, { ArrowFunctionExpression::kKind }>(declaration);
    if !fn_.is_null() {
        return &raw const (*fn_).base_FunctionData.params;
    }
    let cls = Node::As_const::<ClassDeclaration, { ClassDeclaration::kKind }>(declaration);
    if !cls.is_null() {
        body = (*cls).base_ClassData.body;
    } else {
        let cls_expr = Node::As_const::<ClassExpression, { ClassExpression::kKind }>(declaration);
        if !cls_expr.is_null() {
            body = (*cls_expr).base_ClassData.body;
        }
    }
    if body.is_null() {
        return std::ptr::null::<__Cr_vector_Expression_ptr_1a37f>();
    }
    let mut begin_1 = __Cr_vector_Node_ptr_bfb49::begin_const(&raw const (*body).members);
    let end_1 = __Cr_vector_Node_ptr_bfb49::end_const(&raw const (*body).members);
    while !__Cr_op_eq_T_T_1f82b::<*mut Node>(begin_1, end_1) {
        let member = *begin_1.op_deref() as *const Node;
        let method = Node::As_const::<MethodDefinition, { MethodDefinition::kKind }>(member);
        if !method.is_null() && (*method).method_kind == method_kind::kConstructor && !(*method).value.is_null() {
            return &raw const (*(*method).value).base_FunctionData.params;
        }
        __wrap_iter::<*const *mut Node>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    // the implicit constructor
    DeclaredParameters_kNone.p()
}

#[cfg(feature = "redline")]
pub static DeclaredParameters_kNone: rt::Const<__Cr_vector_Expression_ptr_1a37f> = rt::Const::new(rt::zeroed());

/// Adds to `info` the parameter types of the function or class that
/// `binding` names. These are the types of the arguments of its first call
/// or `new` in the tree. Generated code calls a function with arguments of
/// its parameter types, and the call stays in the program.
#[cfg(feature = "redline")]
pub unsafe fn DeriveParameters(builder: *mut Builder, binding: *const Binding, info: *mut BindingInfo) {
    let params = DeclaredParameters(binding);
    if params.is_null() || __Cr_vector_Expression_ptr_1a37f::empty(params) {
        return;
    }
    for reference in rt::values(
        __Cr_vector_Identifier_ptr_0287e::begin_const(&raw const (*binding).references).__i_,
        __Cr_vector_Identifier_ptr_0287e::end_const(&raw const (*binding).references).__i_,
    ) {
        let parent = Builder::ParentOf(builder, &raw mut (*reference).base.base);
        let mut args: *const __Cr_vector_Expression_ptr_1a37f = std::ptr::null::<__Cr_vector_Expression_ptr_1a37f>();
        if parent.is_null() {
            continue;
        }
        let call = Node::As::<CallExpression, { CallExpression::kKind }>(parent);
        if !call.is_null() && (*call).callee == reference as *mut Expression {
            args = &raw const (*call).arguments;
        } else {
            let construct = Node::As::<NewExpression, { NewExpression::kKind }>(parent);
            if !construct.is_null() && (*construct).callee == reference as *mut Expression {
                args = &raw const (*construct).arguments;
            }
        }
        if args.is_null() {
            continue;
        }
        let mut i: usize = 0;
        while i < __Cr_vector_Expression_ptr_1a37f::size(params) {
            let mut type_ = js_type::kUnknown;
            if i < __Cr_vector_Expression_ptr_1a37f::size(args)
                && !(**__Cr_vector_Expression_ptr_1a37f::op_index_const(args, i)).base.Is::<{ SpreadElement::kKind }>()
            {
                let arg = *__Cr_vector_Expression_ptr_1a37f::op_index_const(args, i) as *const Expression;
                let mut arg_binding: *const Binding = std::ptr::null::<Binding>();
                let id = Node::As_const::<Identifier, { Identifier::kKind }>(arg as *const Node);
                if !id.is_null() {
                    arg_binding = ScopeAnalysis::BindingOf(Builder::scopes(builder), id);
                }
                type_ = if !arg_binding.is_null() {
                    Builder::GuessType(builder, arg_binding)
                } else {
                    Builder::GuessType_Expression_ptr(arg)
                };
            }
            vector_JsType::__Cr_push_back_T_7444b(&raw mut (*info).parameters, type_);
            i = i.wrapping_add(1);
        }
        return;
    }
}

// The derivations of the different fields are separate functions, so that
// changes of one field do not touch the code of the other fields.

/// Adds to `info` the property keys of the value of `binding`.
#[cfg(feature = "redline")]
pub unsafe fn DeriveKeys(builder: *mut Builder, binding: *const Binding, info: *mut BindingInfo) {
    DeriveKnownKeys(builder, binding, &raw mut (*info).keys);
}

#[cfg(feature = "redline")]
impl Builder {
    /// The entry of `name` in binding_info_, derived from the tree if new.
    pub unsafe fn InfoEntry(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) -> *mut BindingInfo {
        let it = unordered_map_string_view_BindingInfo::find_string_view_ref(
            &raw mut (*this).binding_info_,
            &raw const name,
        );
        if !__Cr_op_eq_T_T_95895::<basic_string_view<i8, char_traits_i8>, BindingInfo>(
            it,
            unordered_map_string_view_BindingInfo::end(&raw mut (*this).binding_info_),
        ) {
            return &raw mut (*it.op_arrow()).second;
        }
        // Derive the facts once, for the first binding with this name.
        let mut info = BindingInfo::new();
        let _info = rt::guard(&raw mut info);
        let range_1 = ScopeAnalysis::bindings(Self::scopes(this));
        let mut begin_1 = vector_Binding_ptr::begin_const(range_1);
        let end_1 = vector_Binding_ptr::end_const(range_1);
        while !__Cr_op_eq_T_T_1f82b::<*mut Binding>(begin_1, end_1) {
            let binding = *begin_1.op_deref() as *const Binding;
            if op_eq_i8_char_traits_i8_1((*binding).name, name) && (*binding).kind != binding_kind::kImplicit {
                DeriveParameters(this, binding, &raw mut info);
                DeriveKeys(this, binding, &raw mut info);
                break;
            }
            __wrap_iter::<*const *mut Binding>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        &raw mut (*unordered_map_string_view_BindingInfo::try_emplace_BindingInfo(
            &raw mut (*this).binding_info_,
            &mut Tree::Intern((*this).tree_, name),
            &raw mut info,
        )
        .first
        .op_arrow())
        .second
    }

    // --- facts about variables
    // --------------------------------------------------

    /// The facts about the variable `name`. A generator records here what it
    /// knows about a variable that it declares. If nothing is recorded for
    /// `name` yet, the facts derived from the tree come first (see InfoOf).
    pub unsafe fn RecordInfo(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) -> *mut BindingInfo {
        Self::InfoEntry(this, name)
    }

    /// The facts about the variable `name`, or nullptr if nothing is known. If
    /// no generator recorded facts for `name`, this function derives them
    /// from the tree once, for the first binding with this name.
    pub unsafe fn InfoOf(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) -> *const BindingInfo {
        let info = Self::InfoEntry(this, name) as *const BindingInfo;
        if vector_JsType::empty(&raw const (*info).parameters) && vector_KnownKey::empty(&raw const (*info).keys) {
            return std::ptr::null::<BindingInfo>();
        }
        info
    }

    // --- names -------------------------------------------------------------------

    pub unsafe fn EnsureUsedNames(this: *mut Self) {
        if (*this).used_names_valid_ {
            return;
        }
        // The analysis' names are views into tree_'s arena, which outlives the
        // analysis: no copy needed.
        let names = ScopeAnalysis::all_names(Self::scopes(this));
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_const_iterator(
            &raw mut (*this).used_names_.base,
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::begin_const::<
                basic_string_view<i8, char_traits_i8>,
            >(names as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>),
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::end_const::<
                basic_string_view<i8, char_traits_i8>,
            >(names as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>),
        );
        (*this).used_names_valid_ = true;
    }

    // --- names ----------------------------------------------------------------

    /// A name of the form <prefix><n> unused anywhere in the program.
    pub unsafe fn FreshName(
        this: *mut Self,
        prefix: basic_string_view<i8, char_traits_i8>,
    ) -> basic_string_view<i8, char_traits_i8> {
        Self::EnsureUsedNames(this);
        rt::local!(key, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(key, prefix, rt::zeroed!(allocator<i8>));
        let _key = rt::guard(key);
        let counter = unordered_map_string_i32::__Cr_op_index_string_ref_38967(&raw mut (*this).name_counters_, key);
        loop {
            let mut candidate = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_1, basic_string<i8>);
                to_string_i32(t_1.p(), {
                    let v_2 = *counter;
                    *counter = v_2.wrapping_add(1);
                    v_2
                });
                op_add_i8_char_traits_i8_allocator_i8_string_ref(&raw mut candidate, key, t_1.live());
            }
            let _candidate = rt::guard(&raw mut candidate);
            if !container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::container_internal_contains_string_string_ref_const_3528_a6182(&raw const (*this).used_names_.base, &raw const candidate) {
                let interned = Tree::Intern((*this).tree_, <basic_string<i8>>::to_string_view(&raw const candidate));
                container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(&raw mut (*this).used_names_.base, interned);
                return interned;
            }
        }
    }

    /// Marks `names` as taken for FreshName() (e.g. the names of a splice
    /// donor). The views may point anywhere; they are copied into the tree.
    pub unsafe fn ReserveNames(this: *mut Self, names: *const flat_hash_set_string_view_8258) {
        Self::EnsureUsedNames(this);
        let mut begin_1 =
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::begin_const::<
                basic_string_view<i8, char_traits_i8>,
            >(names as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>);
        let end_1 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::end_const::<
            basic_string_view<i8, char_traits_i8>,
        >(names as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy_string_view>);
        while container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<
            FlatHashSetPolicy_string_view,
            basic_string_view<i8, char_traits_i8>,
        >(&raw const begin_1, &raw const end_1)
        {
            let name =
                *raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::container_internal_op_deref_const_28f20(
                    &raw const begin_1,
                );
            if !container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::container_internal_contains_string_view_string_view_ref_const_3528_5570a(&raw const (*this).used_names_.base, &raw const name) {
                container_internal_raw_hash_set_60269::<FlatHashSetPolicy_string_view>::insert_string_view(&raw mut (*this).used_names_.base, Tree::Intern((*this).tree_, name));
            }
            raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::op_inc(&raw mut begin_1);
        }
    }
}

/// Coarse value types used to pick plausible operands and methods. This is
/// not a type system; it is a guess derived from declarations.
pub type JsType = u8;
pub mod js_type {
    pub const kUnknown: u8 = 0;
    pub const kNumber: u8 = 1;
    pub const kString: u8 = 2;
    pub const kBoolean: u8 = 3;
    pub const kBigInt: u8 = 4;
    pub const kSymbol: u8 = 5;
    pub const kNullish: u8 = 6;
    pub const kArray: u8 = 7;
    pub const kObject: u8 = 8;
    pub const kFunction: u8 = 9;
    pub const kClass: u8 = 10;
    pub const kRegExp: u8 = 11;
    pub const kMap: u8 = 12;
    pub const kSet: u8 = 13;
    pub const kPromise: u8 = 14;
    pub const kTypedArray: u8 = 15;
    pub const kArrayBuffer: u8 = 16;
    pub const kDate: u8 = 17;
    pub const kError: u8 = 18;
    /// Builtin object types of the typed model (core/environment_typed.cc).
    pub const kDataView: u8 = 19;
    pub const kSharedArrayBuffer: u8 = 20;
    pub const kWeakMap: u8 = 21;
    pub const kWeakSet: u8 = 22;
    pub const kWeakRef: u8 = 23;
    pub const kFinalizationRegistry: u8 = 24;
    /// iterator helpers: map, filter, take, toArray, ...
    pub const kIterator: u8 = 25;
    pub const kDisposableStack: u8 = 26;
    pub const kAsyncDisposableStack: u8 = 27;
    pub const kTemporalInstant: u8 = 28;
    pub const kTemporalDuration: u8 = 29;
    pub const kTemporalPlainDate: u8 = 30;
    pub const kTemporalPlainTime: u8 = 31;
    pub const kTemporalPlainDateTime: u8 = 32;
    pub const kTemporalPlainYearMonth: u8 = 33;
    pub const kTemporalPlainMonthDay: u8 = 34;
    pub const kTemporalZonedDateTime: u8 = 35;
    pub const kIntlLocale: u8 = 36;
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub name: basic_string_view<i8, char_traits_i8>,
    pub type_: JsType,
    /// nullptr for globals/builtins
    pub binding: *mut Binding,
    pub is_constant: bool,
}

#[cfg(feature = "redline")]
impl Variable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: basic_string_view::<i8, char_traits_i8>::new(),
            type_: js_type::kUnknown,
            binding: std::ptr::null_mut::<Binding>(),
            is_constant: false,
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).name = (*p1).name;
        (*this).type_ = (*p1).type_;
        (*this).binding = (*p1).binding;
        (*this).is_constant = (*p1).is_constant;
        this
    }
}

/// A property key that a value has, with what is known about its value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownKey {
    pub name: basic_string_view<i8, char_traits_i8>,
    pub type_: JsType,
    /// The number of parameters of a method, or -1 for a data property.
    pub arity: i32,
    /// For a class: true for a key of its instances, false for a static key.
    pub on_instance: bool,
}

/// Facts about the value of a variable that its JsType guess does not give.
/// Generators record them for the variables that they declare. For older
/// variables, Builder::InfoOf() derives them from the tree. Missing data is
/// normal: each field can be empty.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingInfo {
    /// The types of the parameters of a function or of a class constructor,
    /// in order.
    pub parameters: vector_JsType,
    /// Property keys that the value has.
    pub keys: vector_KnownKey,
}

#[cfg(feature = "redline")]
impl rt::Destroy for BindingInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BindingInfo) { BindingInfo::dtor(this) }
}

#[cfg(feature = "redline")]
impl BindingInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { parameters: vector_JsType::new(), keys: vector_KnownKey::new() } }

    #[inline]
    pub unsafe fn new_BindingInfo_ref(p1: *mut Self) -> Self {
        Self {
            parameters: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).parameters),
            keys: vector_KnownKey::__Cr_new_T_8c437(&raw mut (*p1).keys),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_KnownKey::__Cr_dtor_6810b(&raw mut (*this).keys);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).parameters);
    }
}

/// What a mutator may do at a node.
pub type ExpressionRole = i32;
pub mod expression_role {
    /// an ordinary expression: may be replaced by any expression
    pub const kValue: i32 = 0;
    /// assignment target: may only be replaced by another target
    pub const kTarget: i32 = 1;
    /// declaration name, property key, label, pattern part, ...
    pub const kNotReplaceable: i32 = 2;
}

/// A private name `#name` that an enclosing class declares, and what code can
/// do with it without an error.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateName {
    /// without the '#'
    pub name: basic_string_view<i8, char_traits_i8>,
    pub is_static: bool,
    /// a field, a method or a getter
    pub readable: bool,
    /// a field or a setter
    pub writable: bool,
    /// a method
    pub callable: bool,
    /// Declared by a class around the innermost class: `this` is never an
    /// instance of that class.
    pub outer: bool,
}

impl PrivateName {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: basic_string_view::<i8, char_traits_i8>::new(),
            is_static: false,
            readable: true,
            writable: true,
            callable: false,
            outer: false,
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).name = (*p1).name;
        (*this).is_static = (*p1).is_static;
        (*this).readable = (*p1).readable;
        (*this).writable = (*p1).writable;
        (*this).callable = (*p1).callable;
        (*this).outer = (*p1).outer;
        this
    }
}

/// A mutable program under construction: a FAST tree plus the analyses and
/// editing primitives mutators and generators need. Analyses are recomputed
/// lazily after structural edits (Invalidate()).
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder {
    pub tree_: *mut Tree,
    pub rng_: *mut Random,
    pub scopes_: unique_ptr_ScopeAnalysis,
    /// Parent of each node, indexed by Node::id (nullptr for the root and for
    /// nodes created after the map was built).
    pub parents_: __Cr_vector_Node_ptr_bfb49,
    pub parents_valid_: bool,
    /// Names FreshName() must avoid; all views are interned in tree_.
    pub used_names_: flat_hash_set_string_view_8258,
    pub used_names_valid_: bool,
    pub name_counters_: unordered_map_string_i32,
    /// Facts about variables (RecordInfo, InfoOf). The keys are interned in
    /// tree_. A node map keeps the values at their addresses when the map
    /// grows.
    pub binding_info_: unordered_map_string_view_BindingInfo,
}

#[cfg(feature = "redline")]
impl rt::Destroy for Builder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Builder) { Builder::dtor(this) }
}

#[cfg(feature = "redline")]
impl Builder {
    #[inline]
    pub unsafe fn tree(this: *mut Self) -> *mut Tree { (*this).tree_ }

    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut Random { (*this).rng_ }

    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut Program { Tree::root((*this).tree_) }
}

// --- statement lists ------------------------------------------------------

/// A position in a statement list: `index` may equal list->size() for an
/// insertion at the end.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_Slot {
    pub list: *mut __Cr_vector_Statement_ptr_35b77,
    pub index: usize,
    /// Program, BlockStatement, SwitchCase, StaticBlock
    pub owner: *mut Node,
}

#[cfg(feature = "redline")]
impl Builder_Slot {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            list: std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
            index: 0,
            owner: std::ptr::null_mut::<Node>(),
        }
    }

    #[inline]
    pub unsafe fn valid(this: *const Self) -> bool { !(*this).list.is_null() }

    #[inline]
    pub unsafe fn statement(this: *const Self) -> *mut Statement {
        if (*this).index < __Cr_vector_Statement_ptr_35b77::size((*this).list) {
            *__Cr_vector_Statement_ptr_35b77::op_index((*this).list, (*this).index)
        } else {
            std::ptr::null_mut::<Statement>()
        }
    }
}

// --- member lists ---------------------------------------------------------

/// A position in the member list of a class body or in the property list
/// of an object literal. `index` may equal the list size for an insertion
/// at the end.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_MemberSlot {
    /// ClassBody or ObjectExpression
    pub owner: *mut Node,
    pub index: usize,
}

// --- syntactic context ----------------------------------------------------

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder_Context {
    pub strict: bool,
    /// `return` allowed
    pub in_function: bool,
    /// `await` allowed
    pub in_async: bool,
    /// `yield` allowed
    pub in_generator: bool,
    /// `continue` allowed (`break` too)
    pub in_loop: bool,
    /// `break` allowed
    pub in_switch: bool,
    /// `super.x` allowed
    pub in_method: bool,
    /// `super()` allowed (if derived)
    pub in_constructor: bool,
    pub has_super_class: bool,
    pub in_static_block: bool,
    pub in_class_field: bool,
    /// `this` meaningful (always syntactically ok)
    pub has_this: bool,
    /// inside a non-arrow function
    pub has_arguments: bool,
    /// enclosing labels
    pub labels: vector_string_view,
    /// The enclosing labels that name a loop: `continue L` needs one.
    pub loop_labels: vector_string_view,
    /// In a static method, static field initializer or static block: `this`
    /// is the class.
    pub static_member: bool,
    /// In a method, field initializer or static block of a class, not of an
    /// object literal: `this` is an instance or (static_member) the class.
    pub class_this: bool,
    /// The private names of the enclosing classes, innermost first.
    pub private_names: vector_PrivateName,
}

#[cfg(feature = "redline")]
impl rt::Destroy for Builder_Context {
    #[inline(always)]
    unsafe fn destroy(this: *mut Builder_Context) { Builder_Context::dtor(this) }
}

#[cfg(feature = "redline")]
impl Builder_Context {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            strict: false,
            in_function: false,
            in_async: false,
            in_generator: false,
            in_loop: false,
            in_switch: false,
            in_method: false,
            in_constructor: false,
            has_super_class: false,
            in_static_block: false,
            in_class_field: false,
            has_this: true,
            has_arguments: false,
            labels: vector_string_view::new(),
            loop_labels: vector_string_view::new(),
            static_member: false,
            class_this: false,
            private_names: vector_PrivateName::new(),
        }
    }

    #[inline]
    pub unsafe fn new_Context_ref(p1: *mut Self) -> Self {
        Self {
            strict: (*p1).strict,
            in_function: (*p1).in_function,
            in_async: (*p1).in_async,
            in_generator: (*p1).in_generator,
            in_loop: (*p1).in_loop,
            in_switch: (*p1).in_switch,
            in_method: (*p1).in_method,
            in_constructor: (*p1).in_constructor,
            has_super_class: (*p1).has_super_class,
            in_static_block: (*p1).in_static_block,
            in_class_field: (*p1).in_class_field,
            has_this: (*p1).has_this,
            has_arguments: (*p1).has_arguments,
            labels: vector_string_view::__Cr_new_T_8c437(&raw mut (*p1).labels),
            loop_labels: vector_string_view::__Cr_new_T_8c437(&raw mut (*p1).loop_labels),
            static_member: (*p1).static_member,
            class_this: (*p1).class_this,
            private_names: vector_PrivateName::__Cr_new_T_8c437(&raw mut (*p1).private_names),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).strict = (*p1).strict;
        (*this).in_function = (*p1).in_function;
        (*this).in_async = (*p1).in_async;
        (*this).in_generator = (*p1).in_generator;
        (*this).in_loop = (*p1).in_loop;
        (*this).in_switch = (*p1).in_switch;
        (*this).in_method = (*p1).in_method;
        (*this).in_constructor = (*p1).in_constructor;
        (*this).has_super_class = (*p1).has_super_class;
        (*this).in_static_block = (*p1).in_static_block;
        (*this).in_class_field = (*p1).in_class_field;
        (*this).has_this = (*p1).has_this;
        (*this).has_arguments = (*p1).has_arguments;
        vector_string_view::__Cr_ctor_T_b7b0f(&raw mut (*this).labels, &raw const (*p1).labels);
        vector_string_view::__Cr_ctor_T_b7b0f(&raw mut (*this).loop_labels, &raw const (*p1).loop_labels);
        (*this).static_member = (*p1).static_member;
        (*this).class_this = (*p1).class_this;
        vector_PrivateName::__Cr_ctor_T_44dc3::<21>(&raw mut (*this).private_names, &raw const (*p1).private_names);
    }

    #[inline]
    pub unsafe fn redline_op_assign_Context_ref_87b0e(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).strict = (*p1).strict;
        (*this).in_function = (*p1).in_function;
        (*this).in_async = (*p1).in_async;
        (*this).in_generator = (*p1).in_generator;
        (*this).in_loop = (*p1).in_loop;
        (*this).in_switch = (*p1).in_switch;
        (*this).in_method = (*p1).in_method;
        (*this).in_constructor = (*p1).in_constructor;
        (*this).has_super_class = (*p1).has_super_class;
        (*this).in_static_block = (*p1).in_static_block;
        (*this).in_class_field = (*p1).in_class_field;
        (*this).has_this = (*p1).has_this;
        (*this).has_arguments = (*p1).has_arguments;
        vector_string_view::__Cr_op_assign_T_d372b(&raw mut (*this).labels, &raw const (*p1).labels);
        vector_string_view::__Cr_op_assign_T_d372b(&raw mut (*this).loop_labels, &raw const (*p1).loop_labels);
        (*this).static_member = (*p1).static_member;
        (*this).class_this = (*p1).class_this;
        vector_PrivateName::__Cr_op_assign_T_863ff::<21>(
            &raw mut (*this).private_names,
            &raw const (*p1).private_names,
        );
        this
    }

    #[inline]
    pub unsafe fn redline_op_assign_Context_ref_bc580(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).strict = (*p1).strict;
        (*this).in_function = (*p1).in_function;
        (*this).in_async = (*p1).in_async;
        (*this).in_generator = (*p1).in_generator;
        (*this).in_loop = (*p1).in_loop;
        (*this).in_switch = (*p1).in_switch;
        (*this).in_method = (*p1).in_method;
        (*this).in_constructor = (*p1).in_constructor;
        (*this).has_super_class = (*p1).has_super_class;
        (*this).in_static_block = (*p1).in_static_block;
        (*this).in_class_field = (*p1).in_class_field;
        (*this).has_this = (*p1).has_this;
        (*this).has_arguments = (*p1).has_arguments;
        vector_string_view::__Cr_op_assign_T_3184f(&raw mut (*this).labels, &raw mut (*p1).labels);
        vector_string_view::__Cr_op_assign_T_3184f(&raw mut (*this).loop_labels, &raw mut (*p1).loop_labels);
        (*this).static_member = (*p1).static_member;
        (*this).class_this = (*p1).class_this;
        vector_PrivateName::__Cr_op_assign_T_3184f(&raw mut (*this).private_names, &raw mut (*p1).private_names);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_PrivateName::__Cr_dtor_6810b(&raw mut (*this).private_names);
        vector_string_view::__Cr_dtor_6810b(&raw mut (*this).loop_labels);
        vector_string_view::__Cr_dtor_6810b(&raw mut (*this).labels);
    }

    #[inline]
    pub unsafe fn break_allowed(this: *const Self) -> bool { (*this).in_loop || (*this).in_switch }
}
