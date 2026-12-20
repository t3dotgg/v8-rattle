// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/instance-type-generator.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_InstanceTypeTree};
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_pair_i32_i32};
use crate::lib::__tree::{__tree_iterator_3432, __tree_iterator_3813, __tree_node_087f, __tree_node_f607};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_4eb0f, __Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::{vector_unique_ptr_Declarable, vector_unique_ptr_InstanceTypeTree};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_3afa, multimap_i32_unique_ptr_InstanceTypeTree};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
};
use crate::lib::unordered_map::unordered_map_1b46;
use crate::src::torque::ast::InstanceTypeConstraints;
use crate::src::torque::copies::lib::__memory::unique_ptr::make_unique_InstanceTypeTree_6d68;
use crate::src::torque::declarable::TypeAlias;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::implementation_visitor::ImplementationVisitor;
use crate::src::torque::source_positions::op_shl;
use crate::src::torque::types::{AggregateType, ClassType, Type, TypeBase};
use crate::src::torque::utils::{
    CapifyStringWithUnderscores, Error_i8_array_ref_5ceb, IncludeGuardScope, MessageBuilder,
    torque_Error_i8_array_ref_string_ref_80_9533b, torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_5bfe1,
    torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_a7e6b,
};
use rt::offset_of;

/// Contains all necessary state for a single class type during the process of
/// assigning instance types, and provides a convenient way to access the list of
/// types that inherit from this one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceTypeTree {
    pub type_: *const ClassType,
    pub children: vector_unique_ptr_InstanceTypeTree,
    /// Start of range for this and subclasses, or INT_MAX.
    pub start: i32,
    /// End of range for this and subclasses, or INT_MIN.
    pub end: i32,
    /// Assigned value for this class itself, or -1 when unassigned.
    pub value: i32,
    /// Number of values assigned for this and subclasses.
    pub num_values: i32,
    /// How many values this needs (not including subclasses).
    pub num_own_values: i32,
}

impl InstanceTypeTree {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_InstanceTypeTree::__Cr_dtor_1356d(&raw mut (*this).children);
    }

    #[inline]
    pub unsafe fn new(type_: *const ClassType) -> Self {
        Self {
            type_,
            children: vector_unique_ptr_InstanceTypeTree::new(),
            start: i32::MAX,
            end: -2147483647 - 1,
            value: -1,
            num_values: 0,
            num_own_values: 0,
        }
    }
}

/// Assembles all class types into a tree, but doesn't yet attempt to assign
/// instance types for them.
pub unsafe fn BuildInstanceTypeTree() -> unique_ptr_InstanceTypeTree {
    // First, build InstanceTypeTree instances for every class but don't try to
    // attach them to their subclasses yet.
    let mut map_by_type: unordered_map_1b46 = unordered_map_1b46::new();
    let _map_by_type = rt::guard(&raw mut map_by_type);
    let mut unparented_types: vector_unique_ptr_InstanceTypeTree = vector_unique_ptr_InstanceTypeTree::new();
    let _unparented_types = rt::guard(&raw mut unparented_types);
    let range_1: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
    for p in rt::each(
        vector_unique_ptr_Declarable::begin_const(range_1).__i_,
        vector_unique_ptr_Declarable::end_const(range_1).__i_,
    ) {
        let alias = TypeAlias::DynamicCast((*p).get()) as *const TypeAlias;
        if !alias.is_null() {
            let type_: *const Type = rt::ok!(TypeAlias::type_(alias));
            let class_type: *const ClassType =
                ClassType::torque_DynamicCast_TypeBase_ptr_1698a(type_ as *const TypeBase);
            if class_type.is_null() {
                continue;
            }
            let map_slot: *mut *mut InstanceTypeTree =
                unordered_map_1b46::op_index_ClassType_ptr_ref(&raw mut map_by_type, &raw const class_type);
            if !(*map_slot).is_null() {
                // We already encountered this type.
                continue;
            }
            let mut type_tree: unique_ptr_InstanceTypeTree = make_unique_InstanceTypeTree_6d68(class_type);
            let _type_tree = rt::guard(&raw mut type_tree);
            *map_slot = type_tree.get();
            vector_unique_ptr_InstanceTypeTree::__Cr_push_back_T_356e9(&raw mut unparented_types, &raw mut type_tree);
        }
    }
    // Second, assemble them all into a tree following the inheritance hierarchy.
    let mut root: unique_ptr_InstanceTypeTree = unique_ptr_InstanceTypeTree::new_157();
    let _root = rt::guard(&raw mut root);
    for type_tree in rt::each(
        vector_unique_ptr_InstanceTypeTree::begin(&raw mut unparented_types).__i_,
        vector_unique_ptr_InstanceTypeTree::end(&raw mut unparented_types).__i_,
    ) {
        let parent: *const ClassType = ClassType::GetSuperClass((*(*type_tree).op_arrow()).type_);
        if parent.is_null() {
            if !op_eq::<InstanceTypeTree, __Cr_default_delete_b7b17<InstanceTypeTree>>(
                root,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                {
                    rt::temp!(t_1, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_5bfe1::<43, 6>(
                                t_1.p(),
                                rt::literal(b"Expected only one root class type. Found: \0"),
                                AggregateType::name((*root.op_arrow()).type_ as *const AggregateType),
                                rt::literal(b" and \0"),
                                AggregateType::name((*(*type_tree).op_arrow()).type_ as *const AggregateType),
                            );
                            t_1.live()
                        },
                        ClassType::GetPosition((*(*type_tree).op_arrow()).type_),
                    );
                }
            }
            unique_ptr_InstanceTypeTree::op_assign_unique_ptr_InstanceTypeTree_ref(&raw mut root, type_tree);
        } else {
            vector_unique_ptr_InstanceTypeTree::__Cr_push_back_T_356e9(
                &raw mut (**unordered_map_1b46::op_index_ClassType_ptr_ref(&raw mut map_by_type, &raw const parent))
                    .children,
                type_tree,
            );
        }
    }
    core::mem::forget(_root);
    root
}

/// Propagates constraints about instance types from children to their parents.
pub unsafe fn PropagateInstanceTypeConstraints(root: *mut InstanceTypeTree) {
    for child in rt::each(
        vector_unique_ptr_InstanceTypeTree::begin(&raw mut (*root).children).__i_,
        vector_unique_ptr_InstanceTypeTree::end(&raw mut (*root).children).__i_,
    ) {
        PropagateInstanceTypeConstraints((*child).get());
        if (*(*child).op_arrow()).start < (*root).start {
            (*root).start = (*(*child).op_arrow()).start;
        }
        if (*(*child).op_arrow()).end > (*root).end {
            (*root).end = (*(*child).op_arrow()).end;
        }
        (*root).num_values = (*root).num_values.wrapping_add((*(*child).op_arrow()).num_values);
    }
    let constraints: *const InstanceTypeConstraints = ClassType::GetInstanceTypeConstraints((*root).type_);
    if !ClassType::IsAbstract((*root).type_) && !ClassType::HasSameInstanceTypeAsParent((*root).type_) {
        (*root).num_own_values = 1;
    }
    (*root).num_values = (*root).num_values.wrapping_add((*root).num_own_values);
    if (*constraints).num_flags_bits != -1 {
        // Children won't get any types assigned; must be done manually in C++.
        vector_unique_ptr_InstanceTypeTree::__Cr_clear_1bb6e(&raw mut (*root).children);
        (*root).num_values = 1i32.wrapping_shl((*constraints).num_flags_bits as u32);
        (*root).num_own_values = (*root).num_values;
        (*root).start = 0;
        (*root).end = (*root).num_values.wrapping_sub(1);
    }
    if (*constraints).value != -1 {
        if (*root).num_own_values != 1 {
            {
                rt::temp!(t_1, MessageBuilder);
                MessageBuilder::Position(
                    {
                        torque_Error_i8_array_ref_string_ref_80_9533b::<50>(
                            t_1.p(),
                            rt::literal(b"Instance type value requested for abstract class \0"),
                            AggregateType::name((*root).type_ as *const AggregateType),
                        );
                        t_1.live()
                    },
                    ClassType::GetPosition((*root).type_),
                );
            }
        }
        (*root).value = (*constraints).value;
        if (*constraints).value < (*root).start {
            (*root).start = (*constraints).value;
        }
        if (*constraints).value > (*root).end {
            (*root).end = (*constraints).value;
        }
    }
}

/// Assigns values for the type itself, not including any children. Returns the
/// next available value.
pub unsafe fn SelectOwnValues(root: *mut InstanceTypeTree, start_value: i32) -> i32 {
    if (*root).value == -1 {
        (*root).value = start_value;
    } else if (*root).value < start_value {
        {
            rt::temp!(t_1, MessageBuilder);
            MessageBuilder::Position(
                {
                    Error_i8_array_ref_5ceb(
                        t_1.p(),
                        rt::literal(b"Failed to assign instance type \0"),
                        &raw mut (*root).value,
                        rt::literal(b" to \0"),
                        AggregateType::name((*root).type_ as *const AggregateType),
                    );
                    t_1.live()
                },
                ClassType::GetPosition((*root).type_),
            );
        }
    }
    (*root).value.wrapping_add((*root).num_own_values)
}

/// Sorting function for types that don't have specific values they must include.
/// Prioritizes bigger type ranges (those with more subtypes) first, and
/// then sorts alphabetically within each size category.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareUnconstrainedTypes {
    pub _empty: u8,
}

impl CompareUnconstrainedTypes {
    #[inline]
    pub unsafe fn call(self, a: *const InstanceTypeTree, b: *const InstanceTypeTree) -> bool {
        if (*a).num_values > (*b).num_values {
            true
        } else if (*a).num_values < (*b).num_values {
            false
        } else {
            rt::zeroed!(__Cr_less_755af<basic_string<i8>>).__Cr_call_string_ref_string_ref_const_50c87(
                AggregateType::name((*a).type_ as *const AggregateType),
                AggregateType::name((*b).type_ as *const AggregateType),
            )
        }
    }
}

/// Assigns concrete values for every instance type range, and sorts the children
/// at each layer of the tree into increasing order. Appends the newly-assigned
/// tree to the destination vector. Returns the first unassigned value after
/// those that have been used.
pub unsafe fn SolveInstanceTypeConstraints_i32(
    mut root: unique_ptr_InstanceTypeTree,
    mut start_value: i32,
    destination: *mut vector_unique_ptr_InstanceTypeTree,
) -> i32 {
    let _root = rt::guard(&raw mut root);
    if (*root.op_arrow()).start < start_value {
        {
            rt::temp!(t_1, MessageBuilder);
            MessageBuilder::Position(
                {
                    Error_i8_array_ref_5ceb(
                        t_1.p(),
                        rt::literal(b"Failed to assign instance type \0"),
                        &raw mut (*root.op_arrow()).start,
                        rt::literal(b" to \0"),
                        AggregateType::name((*root.op_arrow()).type_ as *const AggregateType),
                    );
                    t_1.live()
                },
                ClassType::GetPosition((*root.op_arrow()).type_),
            );
        }
    }
    // First, separate the children into four groups:
    // - The one child that must go first, if it exists;
    // - Children with specific value requirements ("constrained");
    // - Children without specific value requirements ("unconstrained");
    // - The one child that must go last, if it exists.
    let mut lowest_child: unique_ptr_InstanceTypeTree = unique_ptr_InstanceTypeTree::new_157();
    let _lowest_child = rt::guard(&raw mut lowest_child);
    let mut highest_child: unique_ptr_InstanceTypeTree = unique_ptr_InstanceTypeTree::new_157();
    let _highest_child = rt::guard(&raw mut highest_child);
    rt::local!(constrained_children_by_start, multimap_i32_unique_ptr_InstanceTypeTree);
    multimap_i32_unique_ptr_InstanceTypeTree::ctor(constrained_children_by_start);
    let _constrained_children_by_start = rt::guard(constrained_children_by_start);
    // Using std::map because you can't std::move out of a std::set until C++17.
    rt::local!(unconstrained_children_by_size, map_3afa);
    map_3afa::ctor(unconstrained_children_by_size);
    let _unconstrained_children_by_size = rt::guard(unconstrained_children_by_size);
    let range_1 = &raw mut (*root.op_arrow()).children;
    for child in rt::each(
        vector_unique_ptr_InstanceTypeTree::begin(range_1).__i_,
        vector_unique_ptr_InstanceTypeTree::end(range_1).__i_,
    ) {
        if ClassType::IsHighestInstanceTypeWithinParent((*(*child).op_arrow()).type_) {
            if highest_child.to_bool() {
                {
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_a7e6b::<56, 6, 32>(
                                t_2.p(),
                                rt::literal(b"Two classes requested to be the highest instance type: \0"),
                                AggregateType::name((*highest_child.op_arrow()).type_ as *const AggregateType),
                                rt::literal(b" and \0"),
                                AggregateType::name((*(*child).op_arrow()).type_ as *const AggregateType),
                                rt::literal(b" within range for parent class \0"),
                                AggregateType::name((*root.op_arrow()).type_ as *const AggregateType),
                            );
                            t_2.live()
                        },
                        ClassType::GetPosition((*(*child).op_arrow()).type_),
                    );
                }
            }
            if ClassType::IsLowestInstanceTypeWithinParent((*(*child).op_arrow()).type_) {
                {
                    rt::temp!(t_3, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            torque_Error_i8_array_ref_string_ref_80_9533b::<86>(t_3.p(), rt::literal(b"Class requested to be both highest and lowest instance type within its parent range: \0"), AggregateType::name((*(*child).op_arrow()).type_ as *const AggregateType));
                            t_3.live()
                        },
                        ClassType::GetPosition((*(*child).op_arrow()).type_),
                    );
                }
            }
            unique_ptr_InstanceTypeTree::op_assign_unique_ptr_InstanceTypeTree_ref(&raw mut highest_child, child);
        } else if ClassType::IsLowestInstanceTypeWithinParent((*(*child).op_arrow()).type_) {
            if lowest_child.to_bool() {
                {
                    rt::temp!(t_4, MessageBuilder);
                    MessageBuilder::Position(
                        {
                            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_a7e6b::<55, 6, 32>(
                                t_4.p(),
                                rt::literal(b"Two classes requested to be the lowest instance type: \0"),
                                AggregateType::name((*lowest_child.op_arrow()).type_ as *const AggregateType),
                                rt::literal(b" and \0"),
                                AggregateType::name((*(*child).op_arrow()).type_ as *const AggregateType),
                                rt::literal(b" within range for parent class \0"),
                                AggregateType::name((*root.op_arrow()).type_ as *const AggregateType),
                            );
                            t_4.live()
                        },
                        ClassType::GetPosition((*(*child).op_arrow()).type_),
                    );
                }
            }
            unique_ptr_InstanceTypeTree::op_assign_unique_ptr_InstanceTypeTree_ref(&raw mut lowest_child, child);
        } else if (*(*child).op_arrow()).start > (*(*child).op_arrow()).end {
            map_3afa::insert_9d6e(
                unconstrained_children_by_size,
                &mut rt::scoped(__Cr_make_pair_T_T_525_4eb0f::<*mut InstanceTypeTree, InstanceTypeTree>(
                    (*child).get(),
                    child,
                ))
                .0,
            );
        } else {
            multimap_i32_unique_ptr_InstanceTypeTree::insert_b50b(
                constrained_children_by_start,
                &mut rt::scoped(__Cr_make_pair_T_T_525_4eb0f::<i32, InstanceTypeTree>(
                    (*(*child).op_arrow()).start,
                    child,
                ))
                .0,
            );
        }
    }
    vector_unique_ptr_InstanceTypeTree::__Cr_clear_1bb6e(&raw mut (*root.op_arrow()).children);
    let mut own_type_pending = (*root.op_arrow()).num_own_values > 0;
    // Second, iterate and place the children in ascending order.
    if !op_eq::<InstanceTypeTree, __Cr_default_delete_b7b17<InstanceTypeTree>>(
        lowest_child,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        start_value = SolveInstanceTypeConstraints_i32(
            unique_ptr_InstanceTypeTree::new(&raw mut lowest_child),
            start_value,
            &raw mut (*root.op_arrow()).children,
        );
    }
    let mut begin_2: __map_iterator<__tree_iterator_3432> =
        multimap_i32_unique_ptr_InstanceTypeTree::__Cr_begin_3da83(constrained_children_by_start);
    let end_2: __map_iterator<__tree_iterator_3432> =
        multimap_i32_unique_ptr_InstanceTypeTree::__Cr_end_bfaf7(constrained_children_by_start);
    while __Cr_op_ne_T_T_c0603::<i32, unique_ptr_InstanceTypeTree, __tree_node_f607>(begin_2, end_2) {
        {
            let constrained_child_pair: *mut pair<i32, unique_ptr_InstanceTypeTree> =
                __map_iterator::<__tree_iterator_3432>::__Cr_op_deref_const_c8ca7(&raw const begin_2);
            // Select the next constrained child type in ascending order.
            let mut constrained_child: unique_ptr_InstanceTypeTree =
                unique_ptr_InstanceTypeTree::new(&raw mut (*constrained_child_pair).second);
            let _constrained_child = rt::guard(&raw mut constrained_child);
            // Try to place the root type before the constrained child type if it fits.
            if own_type_pending {
                if ((*root.op_arrow()).value != -1 && (*root.op_arrow()).value < (*constrained_child.op_arrow()).start)
                    || ((*root.op_arrow()).value == -1
                        && start_value.wrapping_add((*root.op_arrow()).num_own_values)
                            <= (*constrained_child.op_arrow()).start)
                {
                    start_value = SelectOwnValues(root.get(), start_value);
                    own_type_pending = false;
                }
            }
            // Try to find any unconstrained children that fit before the constrained
            // one. This simple greedy algorithm just puts the biggest unconstrained
            // children in first, which might not fill the space as efficiently as
            // possible but is good enough for our needs.
            let mut it: __map_iterator<__tree_iterator_3813> =
                map_3afa::begin::<__tree_node_087f>(unconstrained_children_by_size);
            while __Cr_op_ne_T_T_c0603::<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree, __tree_node_087f>(
                it,
                map_3afa::end::<__tree_node_087f>(unconstrained_children_by_size),
            ) {
                if (*(*__map_iterator::<__tree_iterator_3813>::__Cr_op_arrow_const_f7497(&raw const it))
                    .second
                    .op_arrow())
                .num_values
                .wrapping_add(start_value)
                    <= (*constrained_child.op_arrow()).start
                {
                    start_value = SolveInstanceTypeConstraints_i32(
                        unique_ptr_InstanceTypeTree::new(
                            &raw mut (*__map_iterator::<__tree_iterator_3813>::__Cr_op_arrow_const_f7497(
                                &raw const it,
                            ))
                            .second,
                        ),
                        start_value,
                        &raw mut (*root.op_arrow()).children,
                    );
                    it = map_3afa::erase___map_iterator_2a5f(unconstrained_children_by_size, it);
                } else {
                    __map_iterator::<__tree_iterator_3813>::op_inc(&raw mut it);
                }
            }
            // Place the constrained child type.
            start_value = SolveInstanceTypeConstraints_i32(
                unique_ptr_InstanceTypeTree::new(&raw mut constrained_child),
                start_value,
                &raw mut (*root.op_arrow()).children,
            );
        }
        __map_iterator::<__tree_iterator_3432>::op_inc(&raw mut begin_2);
    }
    if own_type_pending {
        start_value = SelectOwnValues(root.get(), start_value);
        own_type_pending = false;
    }
    let mut begin_3: __map_iterator<__tree_iterator_3813> =
        map_3afa::begin::<__tree_node_087f>(unconstrained_children_by_size);
    let end_3: __map_iterator<__tree_iterator_3813> = map_3afa::end::<__tree_node_087f>(unconstrained_children_by_size);
    while __Cr_op_ne_T_T_c0603::<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree, __tree_node_087f>(begin_3, end_3) {
        let child_pair: *mut pair<*mut InstanceTypeTree, unique_ptr_InstanceTypeTree> =
            __map_iterator::<__tree_iterator_3813>::__Cr_op_deref_const_c8ca7(&raw const begin_3);
        start_value = SolveInstanceTypeConstraints_i32(
            unique_ptr_InstanceTypeTree::new(&raw mut (*child_pair).second),
            start_value,
            &raw mut (*root.op_arrow()).children,
        );
        __map_iterator::<__tree_iterator_3813>::op_inc(&raw mut begin_3);
    }
    if !op_eq::<InstanceTypeTree, __Cr_default_delete_b7b17<InstanceTypeTree>>(
        highest_child,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        start_value = SolveInstanceTypeConstraints_i32(
            unique_ptr_InstanceTypeTree::new(&raw mut highest_child),
            start_value,
            &raw mut (*root.op_arrow()).children,
        );
    }
    // Finally, set the range for this class to include all placed subclasses.
    (*root.op_arrow()).end = start_value.wrapping_sub(1);
    (*root.op_arrow()).start = if vector_unique_ptr_InstanceTypeTree::empty(&raw const (*root.op_arrow()).children) {
        start_value
    } else {
        (*(*vector_unique_ptr_InstanceTypeTree::front(&raw mut (*root.op_arrow()).children)).op_arrow()).start
    };
    if (*root.op_arrow()).value != -1 && (*root.op_arrow()).value < (*root.op_arrow()).start {
        (*root.op_arrow()).start = (*root.op_arrow()).value;
    }
    (*root.op_arrow()).num_values = (*root.op_arrow()).end.wrapping_sub((*root.op_arrow()).start).wrapping_add(1);
    ClassType::InitializeInstanceTypes(
        (*root.op_arrow()).type_,
        if (*root.op_arrow()).value == -1 {
            __Cr_optional_15d95::<i32>::__Cr_new_fc009()
        } else {
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd((*root.op_arrow()).value)
        },
        optional_pair_i32_i32::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_9be21::<i32, i32>(
            (*root.op_arrow()).start,
            (*root.op_arrow()).end,
        )),
    );
    if (*root.op_arrow()).num_values > 0 {
        vector_unique_ptr_InstanceTypeTree::__Cr_push_back_T_356e9(destination, &raw mut root);
    }
    start_value
}

pub unsafe fn SolveInstanceTypeConstraints(mut root: unique_ptr_InstanceTypeTree) -> unique_ptr_InstanceTypeTree {
    let _root = rt::guard(&raw mut root);
    let mut destination: vector_unique_ptr_InstanceTypeTree = vector_unique_ptr_InstanceTypeTree::new();
    let _destination = rt::guard(&raw mut destination);
    SolveInstanceTypeConstraints_i32(unique_ptr_InstanceTypeTree::new(&raw mut root), 0, &raw mut destination);
    if vector_unique_ptr_InstanceTypeTree::empty(&raw const destination) {
        unique_ptr_InstanceTypeTree::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    } else {
        unique_ptr_InstanceTypeTree::new(vector_unique_ptr_InstanceTypeTree::front(&raw mut destination))
    }
}

pub unsafe fn AssignInstanceTypes() -> unique_ptr_InstanceTypeTree {
    let mut root: unique_ptr_InstanceTypeTree = rt::ok!(BuildInstanceTypeTree());
    let _root = rt::guard(&raw mut root);
    if !op_eq::<InstanceTypeTree, __Cr_default_delete_b7b17<InstanceTypeTree>>(root, std::ptr::null_mut::<rt::c_void>())
    {
        PropagateInstanceTypeConstraints(root.get());
        unique_ptr_InstanceTypeTree::op_assign_unique_ptr_InstanceTypeTree_ref(
            &raw mut root,
            &mut rt::scoped(SolveInstanceTypeConstraints(unique_ptr_InstanceTypeTree::new(&raw mut root))).0,
        );
    }
    core::mem::forget(_root);
    root
}

/// Prints items in macro lists for the given type and its descendants.
/// - definitions: pairs of instance type name and assigned value, such as
///   V(ODDBALL_TYPE, 67). Includes FIRST_*/LAST_* items for each type that has
///   more than one associated InstanceType, with items within those ranges
///   indented for readability.
/// - values: just instance type names, like V(ODDBALL_TYPE). Does not include
///   any FIRST_*/LAST_* range markers.
/// - debug_reader_classes_single: pairs of (ClassName, INSTANCE_TYPE) for
///   classes that have a Torque body (`extern class X extends Y { ... }`) and
///   a single corresponding instance type. Drives consumers that need to map
///   IT -> TqClass debug reader (debug_helper, gen-postmortem-metadata).
/// - debug_reader_classes_multiple: same, for classes with a body and
///   subclasses sharing the IT.
/// - debug_reader_classes_range: triples of (ClassName, FIRST_TYPE, LAST_TYPE)
///   for classes with a body spanning a contiguous IT range.
/// Body-less Torque declarations (`extern class X extends Y;`) get no entry
/// in the debug-reader lists -- Torque emits no TqClass for them.
/// The `it_list_*` streams below reproduce metagen's
/// INSTANCE_TYPE_LIST_{SINGLE,MULTIPLE,RANGE} buckets (instance_types.py)
/// so the torque path (V8_USE_METAGEN=0) can drive the same
/// instance-type-checker.h / instance-type-inl.h consumers as metagen.
/// Unlike the debug-reader lists, these include body-less declarations
/// (HasUndefinedLayout()), because the checkers map IT -> class for every
/// IT-bearing class, not just those Torque has a layout for.
/// TODO(jgruber): remove together with the V8_USE_METAGEN switch
/// once metagen is the sole instance-type generator.
pub unsafe fn PrintInstanceTypes(
    root: *mut InstanceTypeTree,
    definitions: *mut ostream,
    values: *mut ostream,
    debug_reader_classes_single: *mut ostream,
    debug_reader_classes_multiple: *mut ostream,
    debug_reader_classes_range: *mut ostream,
    it_list_single: *mut ostream,
    it_list_multiple: *mut ostream,
    it_list_range: *mut ostream,
    indent: *const basic_string<i8>,
) {
    let mut type_name = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut type_name,
            {
                CapifyStringWithUnderscores(t_1.p(), AggregateType::name((*root).type_ as *const AggregateType));
                t_1.live()
            },
            c"_TYPE".as_ptr(),
        );
    }
    let _type_name = rt::guard(&raw mut type_name);
    rt::local!(inner_indent, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(inner_indent, indent);
    let _inner_indent = rt::guard(inner_indent);
    // Every type gets FIRST_/LAST_ range markers, aliasing the sole value for
    // single-instance-type classes. Generated CSA references the range markers
    // unconditionally (see GetClassInstanceTypeRange), so the single-vs-range
    // decision in DownCastForTorqueClass is made against the values in the
    // active instance-types.h (which may be metagen's, whose class hierarchy
    // can diverge from Torque's) instead of being baked in at Torque codegen
    // time.
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(definitions, indent),
                        c"V(FIRST_".as_ptr(),
                    ),
                    &raw const type_name,
                ),
                c", ".as_ptr(),
            ),
            (*root).start,
        ),
        c") \\\n".as_ptr(),
    );
    if (*root).num_values > 1 {
        <basic_string<i8>>::op_add_assign_i8_ptr(inner_indent, c"  ".as_ptr());
    }
    if (*root).num_own_values == 1 {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(definitions, inner_indent),
                                    c"V(".as_ptr(),
                                ),
                                &raw const type_name,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*root).value,
                    ),
                    c") /* ".as_ptr(),
                ),
                ClassType::GetPosition((*root).type_),
            ),
            c" */\\\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(values, c"  V(".as_ptr()),
                        &raw const type_name,
                    ),
                    c") /* ".as_ptr(),
                ),
                ClassType::GetPosition((*root).type_),
            ),
            c" */\\\n".as_ptr(),
        );
        if !ClassType::DoNotGenerateInstanceTypeCheck((*root).type_) {
            if !ClassType::HasUndefinedLayout((*root).type_) {
                let sink: *mut ostream =
                    if (*root).num_values == 1 { debug_reader_classes_single } else { debug_reader_classes_multiple };
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(sink, c"  V(".as_ptr()),
                                        AggregateType::name((*root).type_ as *const AggregateType),
                                    ),
                                    c", ".as_ptr(),
                                ),
                                &raw const type_name,
                            ),
                            c") /* ".as_ptr(),
                        ),
                        ClassType::GetPosition((*root).type_),
                    ),
                    c" */ \\\n".as_ptr(),
                );
            }
            let it_sink: *mut ostream = if (*root).num_values == 1 { it_list_single } else { it_list_multiple };
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(it_sink, c"  V(".as_ptr()),
                                    AggregateType::name((*root).type_ as *const AggregateType),
                                ),
                                c", ".as_ptr(),
                            ),
                            &raw const type_name,
                        ),
                        c") /* ".as_ptr(),
                    ),
                    ClassType::GetPosition((*root).type_),
                ),
                c" */ \\\n".as_ptr(),
            );
        }
    }
    for child in rt::each(
        vector_unique_ptr_InstanceTypeTree::begin(&raw mut (*root).children).__i_,
        vector_unique_ptr_InstanceTypeTree::end(&raw mut (*root).children).__i_,
    ) {
        PrintInstanceTypes(
            (*child).get(),
            definitions,
            values,
            debug_reader_classes_single,
            debug_reader_classes_multiple,
            debug_reader_classes_range,
            it_list_single,
            it_list_multiple,
            it_list_range,
            inner_indent,
        );
    }
    // We can't emit LAST_STRING_TYPE because it's not a valid flags
    // combination. So if the class type has multiple own values, which only
    // happens when using ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE, then omit
    // the end marker.
    if (*root).num_own_values <= 1 {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(definitions, indent),
                            c"V(LAST_".as_ptr(),
                        ),
                        &raw const type_name,
                    ),
                    c", ".as_ptr(),
                ),
                (*root).end,
            ),
            c") \\\n".as_ptr(),
        );
    }
    if (*root).num_values > 1 {
        // Only output the instance type range for things other than the root type.
        if !ClassType::GetSuperClass((*root).type_).is_null()
            && !ClassType::DoNotGenerateInstanceTypeCheck((*root).type_)
        {
            if !ClassType::HasUndefinedLayout((*root).type_) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(debug_reader_classes_range, c"  V(".as_ptr()),
                                        AggregateType::name((*root).type_ as *const AggregateType),
                                    ),
                                    c", FIRST_".as_ptr(),
                                ),
                                &raw const type_name,
                            ),
                            c", LAST_".as_ptr(),
                        ),
                        &raw const type_name,
                    ),
                    c") \\\n".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(it_list_range, c"  V(".as_ptr()),
                                    AggregateType::name((*root).type_ as *const AggregateType),
                                ),
                                c", FIRST_".as_ptr(),
                            ),
                            &raw const type_name,
                        ),
                        c", LAST_".as_ptr(),
                    ),
                    &raw const type_name,
                ),
                c") \\\n".as_ptr(),
            );
        }
    }
}

impl ImplementationVisitor {
    pub unsafe fn GenerateInstanceTypes(this: *mut Self, output_directory: *const basic_string<i8>) {
        let mut instance_types: unique_ptr_InstanceTypeTree = rt::ok!(AssignInstanceTypes());
        let _instance_types = rt::guard(&raw mut instance_types);
        rt::local!(assigned_instance_types, stringstream);
        stringstream::ctor(assigned_instance_types);
        let _assigned_instance_types = rt::guard(assigned_instance_types);
        rt::local!(values_list, stringstream);
        stringstream::ctor(values_list);
        let _values_list = rt::guard(values_list);
        rt::local!(debug_reader_classes_single, stringstream);
        stringstream::ctor(debug_reader_classes_single);
        let _debug_reader_classes_single = rt::guard(debug_reader_classes_single);
        rt::local!(debug_reader_classes_multiple, stringstream);
        stringstream::ctor(debug_reader_classes_multiple);
        let _debug_reader_classes_multiple = rt::guard(debug_reader_classes_multiple);
        rt::local!(debug_reader_classes_range, stringstream);
        stringstream::ctor(debug_reader_classes_range);
        let _debug_reader_classes_range = rt::guard(debug_reader_classes_range);
        rt::local!(it_list_single, stringstream);
        stringstream::ctor(it_list_single);
        let _it_list_single = rt::guard(it_list_single);
        rt::local!(it_list_multiple, stringstream);
        stringstream::ctor(it_list_multiple);
        let _it_list_multiple = rt::guard(it_list_multiple);
        rt::local!(it_list_range, stringstream);
        stringstream::ctor(it_list_range);
        let _it_list_range = rt::guard(it_list_range);
        if !op_eq::<InstanceTypeTree, __Cr_default_delete_b7b17<InstanceTypeTree>>(
            instance_types,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t_1, basic_string<i8>);
                PrintInstanceTypes(
                    instance_types.get(),
                    (assigned_instance_types as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    (values_list as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    (debug_reader_classes_single as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    (debug_reader_classes_multiple as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    (debug_reader_classes_range as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    (it_list_single as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    (it_list_multiple as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    (it_list_range as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        <basic_string<i8>>::ctor_0(t_1.p(), c"  ".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_1.live()
                    },
                );
            }
        }
        // Emit `torque-generated/instance-types.h`: IT enum + IT-name list. Pure
        // IT concern; consumed via src/objects/instance-types-gen.h's forwarder
        // when V8_USE_METAGEN is 0.
        rt::local!(header, stringstream);
        stringstream::ctor(header);
        let _header = rt::guard(header);
        rt::local!(file_name, basic_string<i8>);
        <basic_string<i8>>::ctor_0(file_name, c"instance-types.h".as_ptr(), rt::zeroed!(allocator<i8>));
        let _file_name = rt::guard(file_name);
        {
            rt::local!(guard, IncludeGuardScope);
            {
                rt::temp!(t_2, basic_string<i8>);
                IncludeGuardScope::ctor(
                    guard,
                    (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), file_name);
                        t_2.live()
                    },
                );
            }
            let _guard = rt::guard(guard);
            op_shl_char_traits_i8_i8_ptr(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"// Instance types for all classes except for those that use InstanceType as flags.\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_ASSIGNED_INSTANCE_TYPES(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t_3, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str__const(t_3.p(), assigned_instance_types);
                        t_3.live()
                    },
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"// Instance types for all classes except for those that use\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"// InstanceType as flags.\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_ASSIGNED_INSTANCE_TYPE_LIST(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t_4, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str__const(t_4.p(), values_list);
                        t_4.live()
                    },
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_5.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_6.p(),
                                output_directory,
                                c"/".as_ptr(),
                            );
                            t_6.live()
                        },
                        file_name,
                    );
                    t_5.live()
                },
                {
                    stringstream::str__const(t_7.p(), header);
                    t_7.live()
                },
            );
        }
        // Emit `torque-generated/debug-reader-classes-list.h`: layout-availability
        // concern (which classes Torque has a body for, and therefore emits a
        // TqClass debug reader for). Consumed by tools/debug_helper and
        // tools/gen-postmortem-metadata.py. Separate file (and separate include
        // guard) from instance-types.h so consumers can include it independently
        // of the IT enum, which they get from metagen via the forwarder.
        rt::local!(debug_classes_header, stringstream);
        stringstream::ctor(debug_classes_header);
        let _debug_classes_header = rt::guard(debug_classes_header);
        rt::local!(debug_classes_file, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            debug_classes_file,
            c"debug-reader-classes-list.h".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _debug_classes_file = rt::guard(debug_classes_file);
        {
            rt::local!(debug_classes_guard, IncludeGuardScope);
            {
                rt::temp!(t_8, basic_string<i8>);
                IncludeGuardScope::ctor(
                    debug_classes_guard,
                    (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_8.p(), debug_classes_file);
                        t_8.live()
                    },
                );
            }
            let _debug_classes_guard = rt::guard(debug_classes_guard);
            op_shl_char_traits_i8_i8_ptr((debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Pairs of (ClassName, INSTANCE_TYPE) for classes that have a\n// Torque body and a single corresponding instance type. The\n// INSTANCE_TYPE symbols resolve via the IT enum provided by\n// instance-types-gen.h (which forwards to metagen's emission\n// by default).\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_DEBUG_READER_CLASSES_SINGLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t_9, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str__const(t_9.p(), debug_reader_classes_single);
                        t_9.live()
                    },
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"// Same, for classes whose IT is also held by subclasses.\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_DEBUG_READER_CLASSES_MULTIPLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t_10, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str__const(t_10.p(), debug_reader_classes_multiple);
                        t_10.live()
                    },
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr((debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Triples of (ClassName, FIRST_TYPE, LAST_TYPE) for classes with\n// a Torque body that span a contiguous IT range.\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_DEBUG_READER_CLASSES_RANGE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t_11, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str__const(t_11.p(), debug_reader_classes_range);
                        t_11.live()
                    },
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_12.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_13.p(),
                                output_directory,
                                c"/".as_ptr(),
                            );
                            t_13.live()
                        },
                        debug_classes_file,
                    );
                    t_12.live()
                },
                {
                    stringstream::str__const(t_14.p(), debug_classes_header);
                    t_14.live()
                },
            );
        }
        // Emit `torque-generated/instance-type-checker-lists.h`: the
        // INSTANCE_TYPE_LIST_{SINGLE,MULTIPLE,RANGE} buckets that metagen emits
        // into metagen/instance-types.h. Provided here so the torque path
        // (V8_USE_METAGEN=0) can satisfy the same consumers. It is
        // included only from src/objects/instance-types-gen.h's #else (torque)
        // branch and is additionally guarded below, so the metagen path never
        // sees it. Remove this file (and the #else include) once metagen is the
        // sole instance-type generator.
        rt::local!(it_lists_header, stringstream);
        stringstream::ctor(it_lists_header);
        let _it_lists_header = rt::guard(it_lists_header);
        rt::local!(it_lists_file, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            it_lists_file,
            c"instance-type-checker-lists.h".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _it_lists_file = rt::guard(it_lists_file);
        {
            rt::local!(it_lists_guard, IncludeGuardScope);
            {
                rt::temp!(t_15, basic_string<i8>);
                IncludeGuardScope::ctor(
                    it_lists_guard,
                    (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_15.p(), it_lists_file);
                        t_15.live()
                    },
                );
            }
            let _it_lists_guard = rt::guard(it_lists_guard);
            op_shl_char_traits_i8_i8_ptr(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#if !V8_USE_METAGEN\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr((it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Pairs of (ClassName, INSTANCE_TYPE) for classes whose instance\n// type is unique to them (no subclasses share it).\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define INSTANCE_TYPE_LIST_SINGLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t_16, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str__const(t_16.p(), it_list_single);
                        t_16.live()
                    },
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr((it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Pairs of (ClassName, INSTANCE_TYPE) for classes that have their\n// own instance type and whose subclasses share it.\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define INSTANCE_TYPE_LIST_MULTIPLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t_17, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str__const(t_17.p(), it_list_multiple);
                        t_17.live()
                    },
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr((it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Triples of (ClassName, FIRST_TYPE, LAST_TYPE) for classes that\n// span a contiguous range of instance types.\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define INSTANCE_TYPE_LIST_RANGE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t_18, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str__const(t_18.p(), it_list_range);
                        t_18.live()
                    },
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#endif  // !V8_USE_METAGEN\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_19, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            Self::WriteFile(
                this,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_19.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_20.p(),
                                output_directory,
                                c"/".as_ptr(),
                            );
                            t_20.live()
                        },
                        it_lists_file,
                    );
                    t_19.live()
                },
                {
                    stringstream::str__const(t_21.p(), it_lists_header);
                    t_21.live()
                },
            );
        }
        GlobalContext::SetInstanceTypesInitialized();
    }
}
