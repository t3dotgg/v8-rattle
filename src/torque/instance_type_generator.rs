// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/instance-type-generator.cc

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::lib::functional::less;
use crate::lib::map::{MapInstanceTypeTree, MultimapInstanceTypeTree, __map_iterator, ne};
use crate::lib::memory::{UniquePtrInstanceTypeTree, allocator, default_delete, eq_unique_ptr, make_unique_with_args_4};
use crate::lib::optional::{OptionalI32Pair, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_move, add_move_str, add_str_string, basic_string};
use crate::lib::tree::{
    TreeIteratorInstanceTypeTreeI32, TreeIteratorInstanceTypeTreeInstanceTypeTree, TreeNodeInstanceTypeTreeI32,
    TreeNodeInstanceTypeTreeInstanceTypeTree,
};
use crate::lib::unordered_map::UnorderedMapInstanceTypeTree;
use crate::lib::utility::{make_pair, make_pair_move, pair};
use crate::lib::vector::{VectorDeclarableUniquePtrAllocator, VectorInstanceTypeTree};
use crate::src::torque::ast::InstanceTypeConstraints;
use crate::src::torque::declarable::TypeAlias;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::implementation_visitor::ImplementationVisitor;
use crate::src::torque::source_positions::print_source_position;
use crate::src::torque::types::{AggregateType, ClassType, Type, TypeBase};
use crate::src::torque::utils::{
    IncludeGuardScope, MessageBuilder, capify_string_with_underscores, error_3, error_4, error_i8_5,
};
use rt::offset_of;

/// Contains all necessary state for a single class type during the process of
/// assigning instance types, and provides a convenient way to access the list of
/// types that inherit from this one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceTypeTree {
    pub type_: *const ClassType,
    pub children: VectorInstanceTypeTree,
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
    pub unsafe fn destroy(this: *mut Self) { VectorInstanceTypeTree::destroy_15(&raw mut (*this).children); }
}

impl Destroy<(), (), (), 0, 0, 0> for InstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { InstanceTypeTree::destroy(this) }
}

impl InstanceTypeTree {
    #[inline]
    pub unsafe fn new(type_: *const ClassType) -> Self {
        Self {
            type_,
            children: VectorInstanceTypeTree::new(),
            start: i32::MAX,
            end: -2147483647 - 1,
            value: -1,
            num_values: 0,
            num_own_values: 0,
        }
    }
}

impl New<*const ClassType, false, (), (), (), false> for InstanceTypeTree {
    #[inline(always)]
    unsafe fn new(type_: *const ClassType) -> Self { InstanceTypeTree::new(type_) }
}

/// Assembles all class types into a tree, but doesn't yet attempt to assign
/// instance types for them.
pub unsafe fn build_instance_type_tree() -> UniquePtrInstanceTypeTree {
    // First, build InstanceTypeTree instances for every class but don't try to
    // attach them to their subclasses yet.
    rt::scoped!(UnorderedMapInstanceTypeTree, map_by_type = UnorderedMapInstanceTypeTree::new());
    rt::scoped!(VectorInstanceTypeTree, unparented_types = VectorInstanceTypeTree::new());
    let range: *const VectorDeclarableUniquePtrAllocator = GlobalContext::all_declarables();
    for p in rt::each(
        VectorDeclarableUniquePtrAllocator::begin_const(range).__i,
        VectorDeclarableUniquePtrAllocator::end_const(range).__i,
    ) {
        let alias = TypeAlias::dynamic_cast((*p).get()) as *const TypeAlias;
        if !alias.is_null() {
            let type_: *const Type = rt::ok!(TypeAlias::type_(alias));
            let class_type: *const ClassType = ClassType::dynamic_cast_2(type_ as *const TypeBase);
            if class_type.is_null() {
                continue;
            }
            let map_slot: *mut *mut InstanceTypeTree =
                UnorderedMapInstanceTypeTree::index_ptr(&raw mut map_by_type, &raw const class_type);
            if !(*map_slot).is_null() {
                // We already encountered this type.
                continue;
            }
            rt::scoped!(
                UniquePtrInstanceTypeTree,
                type_tree = make_unique_with_args_4::<*const ClassType, InstanceTypeTree>(class_type)
            );
            *map_slot = type_tree.get();
            VectorInstanceTypeTree::push_back_move_move_9(&raw mut unparented_types, &raw mut type_tree);
        }
    }
    // Second, assemble them all into a tree following the inheritance hierarchy.
    let mut root: UniquePtrInstanceTypeTree = UniquePtrInstanceTypeTree::new();
    let _root = rt::guard(&raw mut root);
    for type_tree in rt::each(
        VectorInstanceTypeTree::begin(&raw mut unparented_types).__i,
        VectorInstanceTypeTree::end(&raw mut unparented_types).__i,
    ) {
        let parent: *const ClassType = ClassType::get_super_class((*(*type_tree).arrow()).type_);
        if parent.is_null() {
            if !eq_unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>(
                root,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_4::<
                                *const [i8; 43],
                                *const basic_string<i8>,
                                *const [i8; 6],
                                *const basic_string<i8>,
                                *const basic_string<i8>,
                            >(
                                t.p(),
                                rt::literal(b"Expected only one root class type. Found: \0"),
                                AggregateType::name((*root.arrow()).type_ as *const AggregateType),
                                rt::literal(b" and \0"),
                                AggregateType::name((*(*type_tree).arrow()).type_ as *const AggregateType),
                            );
                            t.live()
                        },
                        ClassType::get_position((*(*type_tree).arrow()).type_),
                    );
                }
            }
            UniquePtrInstanceTypeTree::assign_move_unique_ptr_move(&raw mut root, type_tree);
        } else {
            VectorInstanceTypeTree::push_back_move_move_9(
                &raw mut (**UnorderedMapInstanceTypeTree::index_ptr(&raw mut map_by_type, &raw const parent)).children,
                type_tree,
            );
        }
    }
    core::mem::forget(_root);
    root
}

/// Propagates constraints about instance types from children to their parents.
pub unsafe fn propagate_instance_type_constraints(root: *mut InstanceTypeTree) {
    for child in rt::each(
        VectorInstanceTypeTree::begin(&raw mut (*root).children).__i,
        VectorInstanceTypeTree::end(&raw mut (*root).children).__i,
    ) {
        propagate_instance_type_constraints((*child).get());
        if (*(*child).arrow()).start < (*root).start {
            (*root).start = (*(*child).arrow()).start;
        }
        if (*(*child).arrow()).end > (*root).end {
            (*root).end = (*(*child).arrow()).end;
        }
        (*root).num_values = (*root).num_values.wrapping_add((*(*child).arrow()).num_values);
    }
    let constraints: *const InstanceTypeConstraints = ClassType::get_instance_type_constraints((*root).type_);
    if !ClassType::is_abstract((*root).type_) && !ClassType::has_same_instance_type_as_parent((*root).type_) {
        (*root).num_own_values = 1;
    }
    (*root).num_values = (*root).num_values.wrapping_add((*root).num_own_values);
    if (*constraints).num_flags_bits != -1 {
        // Children won't get any types assigned; must be done manually in C++.
        VectorInstanceTypeTree::clear_14(&raw mut (*root).children);
        (*root).num_values = 1i32.wrapping_shl((*constraints).num_flags_bits as u32);
        (*root).num_own_values = (*root).num_values;
        (*root).start = 0;
        (*root).end = (*root).num_values.wrapping_sub(1);
    }
    if (*constraints).value != -1 {
        if (*root).num_own_values != 1 {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_5::<50, *const basic_string<i8>, *const basic_string<i8>>(
                            t.p(),
                            rt::literal(b"Instance type value requested for abstract class \0"),
                            AggregateType::name((*root).type_ as *const AggregateType),
                        );
                        t.live()
                    },
                    ClassType::get_position((*root).type_),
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
pub unsafe fn select_own_values(root: *mut InstanceTypeTree, start_value: i32) -> i32 {
    if (*root).value == -1 {
        (*root).value = start_value;
    } else if (*root).value < start_value {
        {
            rt::temp!(t, MessageBuilder);
            MessageBuilder::position(
                {
                    error_4::<
                        *const [i8; 32],
                        *mut i32,
                        *const [i8; 5],
                        *const basic_string<i8>,
                        *const basic_string<i8>,
                    >(
                        t.p(),
                        rt::literal(b"Failed to assign instance type \0"),
                        &raw mut (*root).value,
                        rt::literal(b" to \0"),
                        AggregateType::name((*root).type_ as *const AggregateType),
                    );
                    t.live()
                },
                ClassType::get_position((*root).type_),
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
            rt::zeroed!(less<basic_string<i8>>).call_string(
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
pub unsafe fn solve_instance_type_constraints_with_start_value(
    mut root: UniquePtrInstanceTypeTree,
    mut start_value: i32,
    destination: *mut VectorInstanceTypeTree,
) -> i32 {
    let _root = rt::guard(&raw mut root);
    if (*root.arrow()).start < start_value {
        {
            rt::temp!(t, MessageBuilder);
            MessageBuilder::position(
                {
                    error_4::<
                        *const [i8; 32],
                        *mut i32,
                        *const [i8; 5],
                        *const basic_string<i8>,
                        *const basic_string<i8>,
                    >(
                        t.p(),
                        rt::literal(b"Failed to assign instance type \0"),
                        &raw mut (*root.arrow()).start,
                        rt::literal(b" to \0"),
                        AggregateType::name((*root.arrow()).type_ as *const AggregateType),
                    );
                    t.live()
                },
                ClassType::get_position((*root.arrow()).type_),
            );
        }
    }
    // First, separate the children into four groups:
    // - The one child that must go first, if it exists;
    // - Children with specific value requirements ("constrained");
    // - Children without specific value requirements ("unconstrained");
    // - The one child that must go last, if it exists.
    rt::scoped!(UniquePtrInstanceTypeTree, lowest_child = UniquePtrInstanceTypeTree::new());
    rt::scoped!(UniquePtrInstanceTypeTree, highest_child = UniquePtrInstanceTypeTree::new());
    rt::local!(constrained_children_by_start, MultimapInstanceTypeTree);
    MultimapInstanceTypeTree::construct(constrained_children_by_start);
    let _constrained_children_by_start = rt::guard(constrained_children_by_start);
    // Using std::map because you can't std::move out of a std::set until C++17.
    rt::local!(unconstrained_children_by_size, MapInstanceTypeTree);
    MapInstanceTypeTree::construct(unconstrained_children_by_size);
    let _unconstrained_children_by_size = rt::guard(unconstrained_children_by_size);
    let range = &raw mut (*root.arrow()).children;
    for child in rt::each(VectorInstanceTypeTree::begin(range).__i, VectorInstanceTypeTree::end(range).__i) {
        if ClassType::is_highest_instance_type_within_parent((*(*child).arrow()).type_) {
            if highest_child.to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_3::<
                                *const [i8; 56],
                                *const basic_string<i8>,
                                [i8; 6],
                                *const basic_string<i8>,
                                *const [i8; 32],
                                *const basic_string<i8>,
                                *const basic_string<i8>,
                                *const basic_string<i8>,
                            >(
                                t.p(),
                                rt::literal(b"Two classes requested to be the highest instance type: \0"),
                                AggregateType::name((*highest_child.arrow()).type_ as *const AggregateType),
                                rt::literal(b" and \0"),
                                AggregateType::name((*(*child).arrow()).type_ as *const AggregateType),
                                rt::literal(b" within range for parent class \0"),
                                AggregateType::name((*root.arrow()).type_ as *const AggregateType),
                            );
                            t.live()
                        },
                        ClassType::get_position((*(*child).arrow()).type_),
                    );
                }
            }
            if ClassType::is_lowest_instance_type_within_parent((*(*child).arrow()).type_) {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_5::<86, *const basic_string<i8>, *const basic_string<i8>>(t.p(), rt::literal(b"Class requested to be both highest and lowest instance type within its parent range: \0"), AggregateType::name((*(*child).arrow()).type_ as *const AggregateType));
                            t.live()
                        },
                        ClassType::get_position((*(*child).arrow()).type_),
                    );
                }
            }
            UniquePtrInstanceTypeTree::assign_move_unique_ptr_move(&raw mut highest_child, child);
        } else if ClassType::is_lowest_instance_type_within_parent((*(*child).arrow()).type_) {
            if lowest_child.to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_3::<
                                *const [i8; 55],
                                *const basic_string<i8>,
                                [i8; 6],
                                *const basic_string<i8>,
                                *const [i8; 32],
                                *const basic_string<i8>,
                                *const basic_string<i8>,
                                *const basic_string<i8>,
                            >(
                                t.p(),
                                rt::literal(b"Two classes requested to be the lowest instance type: \0"),
                                AggregateType::name((*lowest_child.arrow()).type_ as *const AggregateType),
                                rt::literal(b" and \0"),
                                AggregateType::name((*(*child).arrow()).type_ as *const AggregateType),
                                rt::literal(b" within range for parent class \0"),
                                AggregateType::name((*root.arrow()).type_ as *const AggregateType),
                            );
                            t.live()
                        },
                        ClassType::get_position((*(*child).arrow()).type_),
                    );
                }
            }
            UniquePtrInstanceTypeTree::assign_move_unique_ptr_move(&raw mut lowest_child, child);
        } else if (*(*child).arrow()).start > (*(*child).arrow()).end {
            MapInstanceTypeTree::insert_instance_type_tree(
                unconstrained_children_by_size,
                &mut rt::scoped(make_pair_move::<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>(
                    (*child).get(),
                    child,
                ))
                .0,
            );
        } else {
            MultimapInstanceTypeTree::insert(
                constrained_children_by_start,
                &mut rt::scoped(make_pair_move::<i32, UniquePtrInstanceTypeTree>((*(*child).arrow()).start, child)).0,
            );
        }
    }
    VectorInstanceTypeTree::clear_14(&raw mut (*root.arrow()).children);
    let mut own_type_pending = (*root.arrow()).num_own_values > 0;
    // Second, iterate and place the children in ascending order.
    if !eq_unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>(
        lowest_child,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        start_value = solve_instance_type_constraints_with_start_value(
            UniquePtrInstanceTypeTree::new_move(&raw mut lowest_child),
            start_value,
            &raw mut (*root.arrow()).children,
        );
    }
    let mut begin: __map_iterator<TreeIteratorInstanceTypeTreeI32> =
        MultimapInstanceTypeTree::begin(constrained_children_by_start);
    let end: __map_iterator<TreeIteratorInstanceTypeTreeI32> =
        MultimapInstanceTypeTree::end(constrained_children_by_start);
    while ne::<i32, UniquePtrInstanceTypeTree, TreeNodeInstanceTypeTreeI32>(begin, end) {
        {
            let constrained_child_pair: *mut pair<i32, UniquePtrInstanceTypeTree> =
                __map_iterator::<TreeIteratorInstanceTypeTreeI32>::deref(&raw const begin);
            // Select the next constrained child type in ascending order.
            rt::scoped!(
                UniquePtrInstanceTypeTree,
                constrained_child = UniquePtrInstanceTypeTree::new_move(&raw mut (*constrained_child_pair).second)
            );
            // Try to place the root type before the constrained child type if it fits.
            if own_type_pending {
                if ((*root.arrow()).value != -1 && (*root.arrow()).value < (*constrained_child.arrow()).start)
                    || ((*root.arrow()).value == -1
                        && start_value.wrapping_add((*root.arrow()).num_own_values)
                            <= (*constrained_child.arrow()).start)
                {
                    start_value = select_own_values(root.get(), start_value);
                    own_type_pending = false;
                }
            }
            // Try to find any unconstrained children that fit before the constrained
            // one. This simple greedy algorithm just puts the biggest unconstrained
            // children in first, which might not fill the space as efficiently as
            // possible but is good enough for our needs.
            let mut it: __map_iterator<TreeIteratorInstanceTypeTreeInstanceTypeTree> =
                MapInstanceTypeTree::begin(unconstrained_children_by_size);
            while ne::<*mut InstanceTypeTree, UniquePtrInstanceTypeTree, TreeNodeInstanceTypeTreeInstanceTypeTree>(
                it,
                MapInstanceTypeTree::end(unconstrained_children_by_size),
            ) {
                if (*(*__map_iterator::<TreeIteratorInstanceTypeTreeInstanceTypeTree>::arrow(&raw const it))
                    .second
                    .arrow())
                .num_values
                .wrapping_add(start_value)
                    <= (*constrained_child.arrow()).start
                {
                    start_value = solve_instance_type_constraints_with_start_value(
                        UniquePtrInstanceTypeTree::new_move(
                            &raw mut (*__map_iterator::<TreeIteratorInstanceTypeTreeInstanceTypeTree>::arrow(
                                &raw const it,
                            ))
                            .second,
                        ),
                        start_value,
                        &raw mut (*root.arrow()).children,
                    );
                    it =
                        MapInstanceTypeTree::erase_tree_iterator_instance_type_tree(unconstrained_children_by_size, it);
                } else {
                    __map_iterator::<TreeIteratorInstanceTypeTreeInstanceTypeTree>::inc(&raw mut it);
                }
            }
            // Place the constrained child type.
            start_value = solve_instance_type_constraints_with_start_value(
                UniquePtrInstanceTypeTree::new_move(&raw mut constrained_child),
                start_value,
                &raw mut (*root.arrow()).children,
            );
        }
        __map_iterator::<TreeIteratorInstanceTypeTreeI32>::inc(&raw mut begin);
    }
    if own_type_pending {
        start_value = select_own_values(root.get(), start_value);
        own_type_pending = false;
    }
    let mut begin_2: __map_iterator<TreeIteratorInstanceTypeTreeInstanceTypeTree> =
        MapInstanceTypeTree::begin(unconstrained_children_by_size);
    let end_2: __map_iterator<TreeIteratorInstanceTypeTreeInstanceTypeTree> =
        MapInstanceTypeTree::end(unconstrained_children_by_size);
    while ne::<*mut InstanceTypeTree, UniquePtrInstanceTypeTree, TreeNodeInstanceTypeTreeInstanceTypeTree>(
        begin_2, end_2,
    ) {
        let child_pair: *mut pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree> =
            __map_iterator::<TreeIteratorInstanceTypeTreeInstanceTypeTree>::deref(&raw const begin_2);
        start_value = solve_instance_type_constraints_with_start_value(
            UniquePtrInstanceTypeTree::new_move(&raw mut (*child_pair).second),
            start_value,
            &raw mut (*root.arrow()).children,
        );
        __map_iterator::<TreeIteratorInstanceTypeTreeInstanceTypeTree>::inc(&raw mut begin_2);
    }
    if !eq_unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>(
        highest_child,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        start_value = solve_instance_type_constraints_with_start_value(
            UniquePtrInstanceTypeTree::new_move(&raw mut highest_child),
            start_value,
            &raw mut (*root.arrow()).children,
        );
    }
    // Finally, set the range for this class to include all placed subclasses.
    (*root.arrow()).end = start_value.wrapping_sub(1);
    (*root.arrow()).start = if VectorInstanceTypeTree::empty(&raw const (*root.arrow()).children) {
        start_value
    } else {
        (*(*VectorInstanceTypeTree::front(&raw mut (*root.arrow()).children)).arrow()).start
    };
    if (*root.arrow()).value != -1 && (*root.arrow()).value < (*root.arrow()).start {
        (*root.arrow()).start = (*root.arrow()).value;
    }
    (*root.arrow()).num_values = (*root.arrow()).end.wrapping_sub((*root.arrow()).start).wrapping_add(1);
    ClassType::initialize_instance_types(
        (*root.arrow()).type_,
        if (*root.arrow()).value == -1 {
            optional::<i32>::new_2()
        } else {
            optional::<i32>::from_v_ref((*root.arrow()).value)
        },
        OptionalI32Pair::from_v_move(make_pair::<i32, i32>((*root.arrow()).start, (*root.arrow()).end)),
    );
    if (*root.arrow()).num_values > 0 {
        VectorInstanceTypeTree::push_back_move_move_9(destination, &raw mut root);
    }
    start_value
}

pub unsafe fn solve_instance_type_constraints(mut root: UniquePtrInstanceTypeTree) -> UniquePtrInstanceTypeTree {
    let _root = rt::guard(&raw mut root);
    rt::scoped!(VectorInstanceTypeTree, destination = VectorInstanceTypeTree::new());
    solve_instance_type_constraints_with_start_value(
        UniquePtrInstanceTypeTree::new_move(&raw mut root),
        0,
        &raw mut destination,
    );
    if VectorInstanceTypeTree::empty(&raw const destination) {
        UniquePtrInstanceTypeTree::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    } else {
        UniquePtrInstanceTypeTree::new_move(VectorInstanceTypeTree::front(&raw mut destination))
    }
}

pub unsafe fn assign_instance_types() -> UniquePtrInstanceTypeTree {
    let mut root: UniquePtrInstanceTypeTree = rt::ok!(build_instance_type_tree());
    let _root = rt::guard(&raw mut root);
    if !eq_unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>(root, std::ptr::null_mut::<rt::c_void>()) {
        propagate_instance_type_constraints(root.get());
        UniquePtrInstanceTypeTree::assign_move_unique_ptr_move(
            &raw mut root,
            &mut rt::scoped(solve_instance_type_constraints(UniquePtrInstanceTypeTree::new_move(&raw mut root))).0,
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
/// The `it_list*` streams below reproduce metagen's
/// INSTANCE_TYPE_LIST_{SINGLE,MULTIPLE,RANGE} buckets (instance_types.py)
/// so the torque path (V8_USE_METAGEN=0) can drive the same
/// instance-type-checker.h / instance-type-inl.h consumers as metagen.
/// Unlike the debug-reader lists, these include body-less declarations
/// (has_undefined_layout()), because the checkers map IT -> class for every
/// IT-bearing class, not just those Torque has a layout for.
/// TODO(jgruber): remove together with the V8_USE_METAGEN switch
/// once metagen is the sole instance-type generator.
pub unsafe fn print_instance_types(
    root: *mut InstanceTypeTree,
    definitions: *mut basic_ostream,
    values: *mut basic_ostream,
    debug_reader_classes_single: *mut basic_ostream,
    debug_reader_classes_multiple: *mut basic_ostream,
    debug_reader_classes_range: *mut basic_ostream,
    it_list_single: *mut basic_ostream,
    it_list_multiple: *mut basic_ostream,
    it_list_range: *mut basic_ostream,
    indent: *const basic_string<i8>,
) {
    let mut type_name = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        add_move_str(
            &raw mut type_name,
            {
                capify_string_with_underscores(t.p(), AggregateType::name((*root).type_ as *const AggregateType));
                t.live()
            },
            c"_TYPE".as_ptr(),
        );
    }
    let _type_name = rt::guard(&raw mut type_name);
    rt::local!(inner_indent, basic_string<i8>);
    <basic_string<i8>>::construct_copy(inner_indent, indent);
    let _inner_indent = rt::guard(inner_indent);
    // Every type gets FIRST_/LAST_ range markers, aliasing the sole value for
    // single-instance-type classes. Generated CSA references the range markers
    // unconditionally (see get_class_instance_type_range), so the single-vs-range
    // decision in DownCastForTorqueClass is made against the values in the
    // active instance-types.h (which may be metagen's, whose class hierarchy
    // can diverge from Torque's) instead of being baked in at Torque codegen
    // time.
    print_str(
        basic_ostream::shl_i32(
            print_str(
                print_string(print_str(print_string(definitions, indent), c"V(FIRST_".as_ptr()), &raw const type_name),
                c", ".as_ptr(),
            ),
            (*root).start,
        ),
        c") \\\n".as_ptr(),
    );
    if (*root).num_values > 1 {
        <basic_string<i8>>::add_assign_2(inner_indent, c"  ".as_ptr());
    }
    if (*root).num_own_values == 1 {
        print_str(
            print_source_position(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            print_string(
                                print_str(print_string(definitions, inner_indent), c"V(".as_ptr()),
                                &raw const type_name,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*root).value,
                    ),
                    c") /* ".as_ptr(),
                ),
                ClassType::get_position((*root).type_),
            ),
            c" */\\\n".as_ptr(),
        );
        print_str(
            print_source_position(
                print_str(print_string(print_str(values, c"  V(".as_ptr()), &raw const type_name), c") /* ".as_ptr()),
                ClassType::get_position((*root).type_),
            ),
            c" */\\\n".as_ptr(),
        );
        if !ClassType::do_not_generate_instance_type_check((*root).type_) {
            if !ClassType::has_undefined_layout((*root).type_) {
                let sink: *mut basic_ostream =
                    if (*root).num_values == 1 { debug_reader_classes_single } else { debug_reader_classes_multiple };
                print_str(
                    print_source_position(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(sink, c"  V(".as_ptr()),
                                        AggregateType::name((*root).type_ as *const AggregateType),
                                    ),
                                    c", ".as_ptr(),
                                ),
                                &raw const type_name,
                            ),
                            c") /* ".as_ptr(),
                        ),
                        ClassType::get_position((*root).type_),
                    ),
                    c" */ \\\n".as_ptr(),
                );
            }
            let it_sink: *mut basic_ostream = if (*root).num_values == 1 { it_list_single } else { it_list_multiple };
            print_str(
                print_source_position(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(it_sink, c"  V(".as_ptr()),
                                    AggregateType::name((*root).type_ as *const AggregateType),
                                ),
                                c", ".as_ptr(),
                            ),
                            &raw const type_name,
                        ),
                        c") /* ".as_ptr(),
                    ),
                    ClassType::get_position((*root).type_),
                ),
                c" */ \\\n".as_ptr(),
            );
        }
    }
    for child in rt::each(
        VectorInstanceTypeTree::begin(&raw mut (*root).children).__i,
        VectorInstanceTypeTree::end(&raw mut (*root).children).__i,
    ) {
        print_instance_types(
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
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    print_string(
                        print_str(print_string(definitions, indent), c"V(LAST_".as_ptr()),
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
        if !ClassType::get_super_class((*root).type_).is_null()
            && !ClassType::do_not_generate_instance_type_check((*root).type_)
        {
            if !ClassType::has_undefined_layout((*root).type_) {
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(debug_reader_classes_range, c"  V(".as_ptr()),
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
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(it_list_range, c"  V(".as_ptr()),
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
    pub unsafe fn generate_instance_types(this: *mut Self, output_directory: *const basic_string<i8>) {
        rt::scoped!(UniquePtrInstanceTypeTree, instance_types = rt::ok!(assign_instance_types()));
        rt::local!(assigned_instance_types, basic_stringstream);
        basic_stringstream::construct(assigned_instance_types);
        let _assigned_instance_types = rt::guard(assigned_instance_types);
        rt::local!(values_list, basic_stringstream);
        basic_stringstream::construct(values_list);
        let _values_list = rt::guard(values_list);
        rt::local!(debug_reader_classes_single, basic_stringstream);
        basic_stringstream::construct(debug_reader_classes_single);
        let _debug_reader_classes_single = rt::guard(debug_reader_classes_single);
        rt::local!(debug_reader_classes_multiple, basic_stringstream);
        basic_stringstream::construct(debug_reader_classes_multiple);
        let _debug_reader_classes_multiple = rt::guard(debug_reader_classes_multiple);
        rt::local!(debug_reader_classes_range, basic_stringstream);
        basic_stringstream::construct(debug_reader_classes_range);
        let _debug_reader_classes_range = rt::guard(debug_reader_classes_range);
        rt::local!(it_list_single, basic_stringstream);
        basic_stringstream::construct(it_list_single);
        let _it_list_single = rt::guard(it_list_single);
        rt::local!(it_list_multiple, basic_stringstream);
        basic_stringstream::construct(it_list_multiple);
        let _it_list_multiple = rt::guard(it_list_multiple);
        rt::local!(it_list_range, basic_stringstream);
        basic_stringstream::construct(it_list_range);
        let _it_list_range = rt::guard(it_list_range);
        if !eq_unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>(
            instance_types,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                print_instance_types(
                    instance_types.get(),
                    (assigned_instance_types as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    (values_list as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    (debug_reader_classes_single as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    (debug_reader_classes_multiple as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    (debug_reader_classes_range as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    (it_list_single as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    (it_list_multiple as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    (it_list_range as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"  ".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
        }
        // Emit `torque-generated/instance-types.h`: IT enum + IT-name list. Pure
        // IT concern; consumed via src/objects/instance-types-gen.h's forwarder
        // when V8_USE_METAGEN is 0.
        rt::local!(header, basic_stringstream);
        basic_stringstream::construct(header);
        let _header = rt::guard(header);
        rt::local!(file_name, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(file_name, c"instance-types.h".as_ptr(), rt::zeroed!(allocator<i8>));
        let _file_name = rt::guard(file_name);
        {
            rt::local!(guard, IncludeGuardScope);
            {
                rt::temp!(t, basic_string<i8>);
                IncludeGuardScope::construct(
                    guard,
                    (header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), file_name);
                        t.live()
                    },
                );
            }
            let _guard = rt::guard(guard);
            print_str(
                (header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"// Instance types for all classes except for those that use InstanceType as flags.\n".as_ptr(),
            );
            print_str(
                (header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#define TORQUE_ASSIGNED_INSTANCE_TYPES(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string((header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
                    basic_stringstream::str(t.p(), assigned_instance_types);
                    t.live()
                });
            }
            print_str(
                (header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
            print_str(
                (header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"// Instance types for all classes except for those that use\n".as_ptr(),
            );
            print_str(
                (header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"// InstanceType as flags.\n".as_ptr(),
            );
            print_str(
                (header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#define TORQUE_ASSIGNED_INSTANCE_TYPE_LIST(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string((header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
                    basic_stringstream::str(t.p(), values_list);
                    t.live()
                });
            }
            print_str(
                (header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        file_name,
                    );
                    t_2.live()
                },
                {
                    basic_stringstream::str(t_3.p(), header);
                    t_3.live()
                },
            );
        }
        // Emit `torque-generated/debug-reader-classes-list.h`: layout-availability
        // concern (which classes Torque has a body for, and therefore emits a
        // TqClass debug reader for). Consumed by tools/debug_helper and
        // tools/gen-postmortem-metadata.py. Separate file (and separate include
        // guard) from instance-types.h so consumers can include it independently
        // of the IT enum, which they get from metagen via the forwarder.
        rt::local!(debug_classes_header, basic_stringstream);
        basic_stringstream::construct(debug_classes_header);
        let _debug_classes_header = rt::guard(debug_classes_header);
        rt::local!(debug_classes_file, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            debug_classes_file,
            c"debug-reader-classes-list.h".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _debug_classes_file = rt::guard(debug_classes_file);
        {
            rt::local!(debug_classes_guard, IncludeGuardScope);
            {
                rt::temp!(t, basic_string<i8>);
                IncludeGuardScope::construct(
                    debug_classes_guard,
                    (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), debug_classes_file);
                        t.live()
                    },
                );
            }
            let _debug_classes_guard = rt::guard(debug_classes_guard);
            print_str((debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"// Pairs of (ClassName, INSTANCE_TYPE) for classes that have a\n// Torque body and a single corresponding instance type. The\n// INSTANCE_TYPE symbols resolve via the IT enum provided by\n// instance-types-gen.h (which forwards to metagen's emission\n// by default).\n".as_ptr());
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#define TORQUE_DEBUG_READER_CLASSES_SINGLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string(
                    (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    {
                        basic_stringstream::str(t.p(), debug_reader_classes_single);
                        t.live()
                    },
                );
            }
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"// Same, for classes whose IT is also held by subclasses.\n".as_ptr(),
            );
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#define TORQUE_DEBUG_READER_CLASSES_MULTIPLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string(
                    (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    {
                        basic_stringstream::str(t.p(), debug_reader_classes_multiple);
                        t.live()
                    },
                );
            }
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
            print_str((debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"// Triples of (ClassName, FIRST_TYPE, LAST_TYPE) for classes with\n// a Torque body that span a contiguous IT range.\n".as_ptr());
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#define TORQUE_DEBUG_READER_CLASSES_RANGE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string(
                    (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    {
                        basic_stringstream::str(t.p(), debug_reader_classes_range);
                        t.live()
                    },
                );
            }
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        debug_classes_file,
                    );
                    t_2.live()
                },
                {
                    basic_stringstream::str(t_3.p(), debug_classes_header);
                    t_3.live()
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
        rt::local!(it_lists_header, basic_stringstream);
        basic_stringstream::construct(it_lists_header);
        let _it_lists_header = rt::guard(it_lists_header);
        rt::local!(it_lists_file, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            it_lists_file,
            c"instance-type-checker-lists.h".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _it_lists_file = rt::guard(it_lists_file);
        {
            rt::local!(it_lists_guard, IncludeGuardScope);
            {
                rt::temp!(t, basic_string<i8>);
                IncludeGuardScope::construct(
                    it_lists_guard,
                    (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), it_lists_file);
                        t.live()
                    },
                );
            }
            let _it_lists_guard = rt::guard(it_lists_guard);
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#if !V8_USE_METAGEN\n".as_ptr(),
            );
            print_str((it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"// Pairs of (ClassName, INSTANCE_TYPE) for classes whose instance\n// type is unique to them (no subclasses share it).\n".as_ptr());
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#define INSTANCE_TYPE_LIST_SINGLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string(
                    (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        basic_stringstream::str(t.p(), it_list_single);
                        t.live()
                    },
                );
            }
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
            print_str((it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"// Pairs of (ClassName, INSTANCE_TYPE) for classes that have their\n// own instance type and whose subclasses share it.\n".as_ptr());
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#define INSTANCE_TYPE_LIST_MULTIPLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string(
                    (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        basic_stringstream::str(t.p(), it_list_multiple);
                        t.live()
                    },
                );
            }
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
            print_str((it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"// Triples of (ClassName, FIRST_TYPE, LAST_TYPE) for classes that\n// span a contiguous range of instance types.\n".as_ptr());
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#define INSTANCE_TYPE_LIST_RANGE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string(
                    (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        basic_stringstream::str(t.p(), it_list_range);
                        t.live()
                    },
                );
            }
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"#endif  // !V8_USE_METAGEN\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            Self::write_file(
                this,
                {
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        it_lists_file,
                    );
                    t_2.live()
                },
                {
                    basic_stringstream::str(t_3.p(), it_lists_header);
                    t_3.live()
                },
            );
        }
        GlobalContext::set_instance_types_initialized();
    }
}
