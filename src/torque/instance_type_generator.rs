// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/instance-type-generator.cc

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::functional::less;
use crate::lib::map::{
    MapInstanceTypeTree, MapIteratorInstanceTypeTreeI32, MapIteratorInstanceTypeTreeInstanceTypeTree,
    MultimapInstanceTypeTree, ne,
};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, make_unique_with_args_4, unique_ptr};
use crate::lib::optional::{OptionalMoveBaseI32Pair, optional, optional_2};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_copy, add_copy_copy_str, add_str_string, string};
use crate::lib::tree::__tree_node;
use crate::lib::unordered_map::UnorderedMapInstanceTypeTree;
use crate::lib::utility::{PairI32ConstInstanceTypeTree, PairInstanceTypeTree, make_pair, make_pair_move, pair};
use crate::lib::vector::{VectorDeclarable, VectorInstanceTypeTree};
use crate::opaque::{ValueTypeInstanceTypeTreeI32, ValueTypeInstanceTypeTreeInstanceTypeTree};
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
    pub unsafe fn destroy(this: *mut Self) { VectorInstanceTypeTree::destroy_6(&raw mut (*this).children); }
}

rt::forward!(InstanceTypeTree as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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

rt::forward!(InstanceTypeTree as NewWithZone<*const ClassType, (), false, (), (), false>: new(type_: *const ClassType) -> Self = Self::new);

/// Assembles all class types into a tree, but doesn't yet attempt to assign
/// instance types for them.
pub unsafe fn build_instance_type_tree() -> unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> {
    // First, build InstanceTypeTree instances for every class but don't try to
    // attach them to their subclasses yet.
    rt::scoped!(UnorderedMapInstanceTypeTree, map_by_type = UnorderedMapInstanceTypeTree::new());
    rt::scoped!(VectorInstanceTypeTree, unparented_types = VectorInstanceTypeTree::new());
    let range: *const VectorDeclarable = GlobalContext::all_declarables();
    for p in rt::each(VectorDeclarable::begin(range).__i, VectorDeclarable::end(range).__i) {
        let alias = TypeAlias::dynamic_cast((*p).get()) as *const TypeAlias;
        if !alias.is_null() {
            let type_: *const Type = rt::ok!(TypeAlias::type_(alias));
            let class_type: *const ClassType = ClassType::dynamic_cast(type_ as *const TypeBase);
            if class_type.is_null() {
                continue;
            }
            let map_slot: *mut *mut InstanceTypeTree =
                UnorderedMapInstanceTypeTree::index_copy_3(&raw mut map_by_type, &raw const class_type);
            if !(*map_slot).is_null() {
                // We already encountered this type.
                continue;
            }
            rt::scoped!(unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>, type_tree = make_unique_with_args_4::<*const ClassType, InstanceTypeTree>(class_type));
            *map_slot = type_tree.get();
            VectorInstanceTypeTree::push_back_move_5(&raw mut unparented_types, &raw mut type_tree);
        }
    }
    // Second, assemble them all into a tree following the inheritance hierarchy.
    let mut root: unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> =
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new();
    let _root = rt::guard(&raw mut root);
    for type_tree in rt::each(
        VectorInstanceTypeTree::begin_mut(&raw mut unparented_types).__i,
        VectorInstanceTypeTree::end_mut(&raw mut unparented_types).__i,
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
                            error_4::<*const [i8; 43], *const string, *const [i8; 6], *const string, *const string>(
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
            unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::assign_move_unique_ptr(
                &raw mut root,
                type_tree,
            );
        } else {
            VectorInstanceTypeTree::push_back_move_5(
                &raw mut (**UnorderedMapInstanceTypeTree::index_copy_3(&raw mut map_by_type, &raw const parent))
                    .children,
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
        VectorInstanceTypeTree::begin_mut(&raw mut (*root).children).__i,
        VectorInstanceTypeTree::end_mut(&raw mut (*root).children).__i,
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
        VectorInstanceTypeTree::clear_4(&raw mut (*root).children);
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
                        error_i8_5::<50, *const string, *const string>(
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
                    error_4::<*const [i8; 32], *mut i32, *const [i8; 5], *const string, *const string>(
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
            rt::zeroed!(less<string>).call(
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
    mut root: unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
    mut start_value: i32,
    destination: *mut VectorInstanceTypeTree,
) -> i32 {
    let _root = rt::guard(&raw mut root);
    if (*root.arrow()).start < start_value {
        {
            rt::temp!(t, MessageBuilder);
            MessageBuilder::position(
                {
                    error_4::<*const [i8; 32], *mut i32, *const [i8; 5], *const string, *const string>(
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
    rt::scoped!(unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>, lowest_child = unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new());
    rt::scoped!(unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>, highest_child = unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new());
    rt::local!(constrained_children_by_start, MultimapInstanceTypeTree);
    MultimapInstanceTypeTree::construct(constrained_children_by_start);
    let _constrained_children_by_start = rt::guard(constrained_children_by_start);
    // Using std::map because you can't std::move out of a std::set until C++17.
    rt::local!(unconstrained_children_by_size, MapInstanceTypeTree);
    MapInstanceTypeTree::construct(unconstrained_children_by_size);
    let _unconstrained_children_by_size = rt::guard(unconstrained_children_by_size);
    let range = &raw mut (*root.arrow()).children;
    for child in rt::each(VectorInstanceTypeTree::begin_mut(range).__i, VectorInstanceTypeTree::end_mut(range).__i) {
        if ClassType::is_highest_instance_type_within_parent((*(*child).arrow()).type_) {
            if highest_child.to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_3::<
                                *const [i8; 56],
                                *const string,
                                [i8; 6],
                                *const string,
                                *const [i8; 32],
                                *const string,
                                *const string,
                                *const string,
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
                            error_i8_5::<86, *const string, *const string>(t.p(), rt::literal(b"Class requested to be both highest and lowest instance type within its parent range: \0"), AggregateType::name((*(*child).arrow()).type_ as *const AggregateType));
                            t.live()
                        },
                        ClassType::get_position((*(*child).arrow()).type_),
                    );
                }
            }
            unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::assign_move_unique_ptr(
                &raw mut highest_child,
                child,
            );
        } else if ClassType::is_lowest_instance_type_within_parent((*(*child).arrow()).type_) {
            if lowest_child.to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_3::<
                                *const [i8; 55],
                                *const string,
                                [i8; 6],
                                *const string,
                                *const [i8; 32],
                                *const string,
                                *const string,
                                *const string,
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
            unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::assign_move_unique_ptr(
                &raw mut lowest_child,
                child,
            );
        } else if (*(*child).arrow()).start > (*(*child).arrow()).end {
            MapInstanceTypeTree::insert_pair(
                unconstrained_children_by_size,
                &mut rt::scoped(make_pair_move::<
                    *mut InstanceTypeTree,
                    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
                >((*child).get(), child))
                .0,
            );
        } else {
            MultimapInstanceTypeTree::insert(
                constrained_children_by_start,
                &mut rt::scoped(make_pair_move::<i32, unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>(
                    (*(*child).arrow()).start,
                    child,
                ))
                .0,
            );
        }
    }
    VectorInstanceTypeTree::clear_4(&raw mut (*root.arrow()).children);
    let mut own_type_pending = (*root.arrow()).num_own_values > 0;
    // Second, iterate and place the children in ascending order.
    if !eq_unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>(
        lowest_child,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        start_value = solve_instance_type_constraints_with_start_value(
            unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new_move(&raw mut lowest_child),
            start_value,
            &raw mut (*root.arrow()).children,
        );
    }
    let mut begin: MapIteratorInstanceTypeTreeI32 = MultimapInstanceTypeTree::begin_mut(constrained_children_by_start);
    let end: MapIteratorInstanceTypeTreeI32 = MultimapInstanceTypeTree::end_mut(constrained_children_by_start);
    while ne::<
        i32,
        unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
        __tree_node<ValueTypeInstanceTypeTreeI32, PairI32ConstInstanceTypeTree>,
    >(begin, end)
    {
        {
            let constrained_child_pair: *mut PairI32ConstInstanceTypeTree =
                MapIteratorInstanceTypeTreeI32::deref(&raw const begin);
            // Select the next constrained child type in ascending order.
            rt::scoped!(unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>, constrained_child = unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new_move(&raw mut (*constrained_child_pair).second));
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
            let mut it: MapIteratorInstanceTypeTreeInstanceTypeTree =
                MapInstanceTypeTree::begin_mut(unconstrained_children_by_size);
            while ne::<
                *mut InstanceTypeTree,
                unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
                __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
            >(it, MapInstanceTypeTree::end_mut(unconstrained_children_by_size))
            {
                if (*(*MapIteratorInstanceTypeTreeInstanceTypeTree::arrow(&raw const it)).second.arrow())
                    .num_values
                    .wrapping_add(start_value)
                    <= (*constrained_child.arrow()).start
                {
                    start_value = solve_instance_type_constraints_with_start_value(
                        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new_move(
                            &raw mut (*MapIteratorInstanceTypeTreeInstanceTypeTree::arrow(&raw const it)).second,
                        ),
                        start_value,
                        &raw mut (*root.arrow()).children,
                    );
                    it = MapInstanceTypeTree::erase_tree_iterator(unconstrained_children_by_size, it);
                } else {
                    MapIteratorInstanceTypeTreeInstanceTypeTree::inc(&raw mut it);
                }
            }
            // Place the constrained child type.
            start_value = solve_instance_type_constraints_with_start_value(
                unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new_move(&raw mut constrained_child),
                start_value,
                &raw mut (*root.arrow()).children,
            );
        }
        MapIteratorInstanceTypeTreeI32::inc(&raw mut begin);
    }
    if own_type_pending {
        start_value = select_own_values(root.get(), start_value);
        own_type_pending = false;
    }
    let mut begin_2: MapIteratorInstanceTypeTreeInstanceTypeTree =
        MapInstanceTypeTree::begin_mut(unconstrained_children_by_size);
    let end_2: MapIteratorInstanceTypeTreeInstanceTypeTree =
        MapInstanceTypeTree::end_mut(unconstrained_children_by_size);
    while ne::<
        *mut InstanceTypeTree,
        unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
        __tree_node<ValueTypeInstanceTypeTreeInstanceTypeTree, PairInstanceTypeTree>,
    >(begin_2, end_2)
    {
        let child_pair: *mut PairInstanceTypeTree =
            MapIteratorInstanceTypeTreeInstanceTypeTree::deref(&raw const begin_2);
        start_value = solve_instance_type_constraints_with_start_value(
            unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new_move(&raw mut (*child_pair).second),
            start_value,
            &raw mut (*root.arrow()).children,
        );
        MapIteratorInstanceTypeTreeInstanceTypeTree::inc(&raw mut begin_2);
    }
    if !eq_unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>(
        highest_child,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        start_value = solve_instance_type_constraints_with_start_value(
            unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new_move(&raw mut highest_child),
            start_value,
            &raw mut (*root.arrow()).children,
        );
    }
    // Finally, set the range for this class to include all placed subclasses.
    (*root.arrow()).end = start_value.wrapping_sub(1);
    (*root.arrow()).start = if VectorInstanceTypeTree::empty(&raw const (*root.arrow()).children) {
        start_value
    } else {
        (*(*VectorInstanceTypeTree::front_mut(&raw mut (*root.arrow()).children)).arrow()).start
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
        optional_2::<pair<i32, i32>, OptionalMoveBaseI32Pair>::from_v(make_pair::<i32, i32>(
            (*root.arrow()).start,
            (*root.arrow()).end,
        )),
    );
    if (*root.arrow()).num_values > 0 {
        VectorInstanceTypeTree::push_back_move_5(destination, &raw mut root);
    }
    start_value
}

pub unsafe fn solve_instance_type_constraints(
    mut root: unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
) -> unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> {
    let _root = rt::guard(&raw mut root);
    rt::scoped!(VectorInstanceTypeTree, destination = VectorInstanceTypeTree::new());
    solve_instance_type_constraints_with_start_value(
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new_move(&raw mut root),
        0,
        &raw mut destination,
    );
    if VectorInstanceTypeTree::empty(&raw const destination) {
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::from_mutrtcvoid(std::ptr::null_mut::<
            rt::c_void,
        >())
    } else {
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new_move(VectorInstanceTypeTree::front_mut(
            &raw mut destination,
        ))
    }
}

pub unsafe fn assign_instance_types() -> unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> {
    let mut root: unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> = rt::ok!(build_instance_type_tree());
    let _root = rt::guard(&raw mut root);
    if !eq_unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>(root, std::ptr::null_mut::<rt::c_void>()) {
        propagate_instance_type_constraints(root.get());
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::assign_move_unique_ptr(
            &raw mut root,
            &mut rt::scoped(solve_instance_type_constraints(unique_ptr::<
                InstanceTypeTree,
                default_delete<InstanceTypeTree>,
            >::new_move(&raw mut root)))
            .0,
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
    definitions: *mut ostream,
    values: *mut ostream,
    debug_reader_classes_single: *mut ostream,
    debug_reader_classes_multiple: *mut ostream,
    debug_reader_classes_range: *mut ostream,
    it_list_single: *mut ostream,
    it_list_multiple: *mut ostream,
    it_list_range: *mut ostream,
    indent: *const string,
) {
    let mut type_name = rt::room!(string);
    {
        rt::temp!(t, string);
        add_str_string(
            &raw mut type_name,
            {
                capify_string_with_underscores(t.p(), AggregateType::name((*root).type_ as *const AggregateType));
                t.live()
            },
            c"_TYPE".as_ptr(),
        );
    }
    let _type_name = rt::guard(&raw mut type_name);
    rt::scoped!(string, inner_indent = string::new_copy(indent));
    // Every type gets FIRST_/LAST_ range markers, aliasing the sole value for
    // single-instance-type classes. Generated CSA references the range markers
    // unconditionally (see get_class_instance_type_range), so the single-vs-range
    // decision in DownCastForTorqueClass is made against the values in the
    // active instance-types.h (which may be metagen's, whose class hierarchy
    // can diverge from Torque's) instead of being baked in at Torque codegen
    // time.
    print_str(
        ostream::shl_i32(
            print_str(
                print_string(print_str(print_string(definitions, indent), c"V(FIRST_".as_ptr()), &raw const type_name),
                c", ".as_ptr(),
            ),
            (*root).start,
        ),
        c") \\\n".as_ptr(),
    );
    if (*root).num_values > 1 {
        string::add_assign_2(&raw mut inner_indent, c"  ".as_ptr());
    }
    if (*root).num_own_values == 1 {
        print_str(
            print_source_position(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            print_string(
                                print_str(print_string(definitions, &raw const inner_indent), c"V(".as_ptr()),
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
                let sink: *mut ostream =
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
            let it_sink: *mut ostream = if (*root).num_values == 1 { it_list_single } else { it_list_multiple };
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
        VectorInstanceTypeTree::begin_mut(&raw mut (*root).children).__i,
        VectorInstanceTypeTree::end_mut(&raw mut (*root).children).__i,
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
            &raw const inner_indent,
        );
    }
    // We can't emit LAST_STRING_TYPE because it's not a valid flags
    // combination. So if the class type has multiple own values, which only
    // happens when using ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE, then omit
    // the end marker.
    if (*root).num_own_values <= 1 {
        print_str(
            ostream::shl_i32(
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
    pub unsafe fn generate_instance_types(this: *mut Self, output_directory: *const string) {
        rt::scoped!(unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>, instance_types = rt::ok!(assign_instance_types()));
        rt::local!(assigned_instance_types, stringstream);
        stringstream::construct(assigned_instance_types);
        let _assigned_instance_types = rt::guard(assigned_instance_types);
        rt::local!(values_list, stringstream);
        stringstream::construct(values_list);
        let _values_list = rt::guard(values_list);
        rt::local!(debug_reader_classes_single, stringstream);
        stringstream::construct(debug_reader_classes_single);
        let _debug_reader_classes_single = rt::guard(debug_reader_classes_single);
        rt::local!(debug_reader_classes_multiple, stringstream);
        stringstream::construct(debug_reader_classes_multiple);
        let _debug_reader_classes_multiple = rt::guard(debug_reader_classes_multiple);
        rt::local!(debug_reader_classes_range, stringstream);
        stringstream::construct(debug_reader_classes_range);
        let _debug_reader_classes_range = rt::guard(debug_reader_classes_range);
        rt::local!(it_list_single, stringstream);
        stringstream::construct(it_list_single);
        let _it_list_single = rt::guard(it_list_single);
        rt::local!(it_list_multiple, stringstream);
        stringstream::construct(it_list_multiple);
        let _it_list_multiple = rt::guard(it_list_multiple);
        rt::local!(it_list_range, stringstream);
        stringstream::construct(it_list_range);
        let _it_list_range = rt::guard(it_list_range);
        if !eq_unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>(
            instance_types,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            print_instance_types(
                instance_types.get(),
                (assigned_instance_types as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (values_list as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (debug_reader_classes_single as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (debug_reader_classes_multiple as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (debug_reader_classes_range as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (it_list_single as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (it_list_multiple as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (it_list_range as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                &rt::scoped(string::with_s(c"  ".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        // Emit `torque-generated/instance-types.h`: IT enum + IT-name list. Pure
        // IT concern; consumed via src/objects/instance-types-gen.h's forwarder
        // when V8_USE_METAGEN is 0.
        rt::local!(header, stringstream);
        stringstream::construct(header);
        let _header = rt::guard(header);
        rt::scoped!(string, file_name = string::with_s(c"instance-types.h".as_ptr(), rt::zeroed!(allocator<i8>)));
        {
            rt::local!(guard, IncludeGuardScope);
            IncludeGuardScope::construct(
                guard,
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                &mut rt::scoped(string::new_copy(&raw const file_name)).0,
            );
            let _guard = rt::guard(guard);
            print_str(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"// Instance types for all classes except for those that use InstanceType as flags.\n".as_ptr(),
            );
            print_str(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_ASSIGNED_INSTANCE_TYPES(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                print_string((header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                    stringstream::str(t.p(), assigned_instance_types);
                    t.live()
                });
            }
            print_str((header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"\n".as_ptr());
            print_str(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"// Instance types for all classes except for those that use\n".as_ptr(),
            );
            print_str(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"// InstanceType as flags.\n".as_ptr(),
            );
            print_str(
                (header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_ASSIGNED_INSTANCE_TYPE_LIST(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                print_string((header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                    stringstream::str(t.p(), values_list);
                    t.live()
                });
            }
            print_str((header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"\n".as_ptr());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            Self::write_file(
                this,
                {
                    add_copy(
                        t_2.p(),
                        {
                            add_copy_copy_str(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        &raw const file_name,
                    );
                    t_2.live()
                },
                {
                    stringstream::str(t_3.p(), header);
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
        rt::local!(debug_classes_header, stringstream);
        stringstream::construct(debug_classes_header);
        let _debug_classes_header = rt::guard(debug_classes_header);
        rt::scoped!(
            string,
            debug_classes_file = string::with_s(c"debug-reader-classes-list.h".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::local!(debug_classes_guard, IncludeGuardScope);
            IncludeGuardScope::construct(
                debug_classes_guard,
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                &mut rt::scoped(string::new_copy(&raw const debug_classes_file)).0,
            );
            let _debug_classes_guard = rt::guard(debug_classes_guard);
            print_str((debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Pairs of (ClassName, INSTANCE_TYPE) for classes that have a\n// Torque body and a single corresponding instance type. The\n// INSTANCE_TYPE symbols resolve via the IT enum provided by\n// instance-types-gen.h (which forwards to metagen's emission\n// by default).\n".as_ptr());
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_DEBUG_READER_CLASSES_SINGLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                print_string(
                    (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str(t.p(), debug_reader_classes_single);
                        t.live()
                    },
                );
            }
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"// Same, for classes whose IT is also held by subclasses.\n".as_ptr(),
            );
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_DEBUG_READER_CLASSES_MULTIPLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                print_string(
                    (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str(t.p(), debug_reader_classes_multiple);
                        t.live()
                    },
                );
            }
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            print_str((debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Triples of (ClassName, FIRST_TYPE, LAST_TYPE) for classes with\n// a Torque body that span a contiguous IT range.\n".as_ptr());
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define TORQUE_DEBUG_READER_CLASSES_RANGE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                print_string(
                    (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    {
                        stringstream::str(t.p(), debug_reader_classes_range);
                        t.live()
                    },
                );
            }
            print_str(
                (debug_classes_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            Self::write_file(
                this,
                {
                    add_copy(
                        t_2.p(),
                        {
                            add_copy_copy_str(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        &raw const debug_classes_file,
                    );
                    t_2.live()
                },
                {
                    stringstream::str(t_3.p(), debug_classes_header);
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
        rt::local!(it_lists_header, stringstream);
        stringstream::construct(it_lists_header);
        let _it_lists_header = rt::guard(it_lists_header);
        rt::scoped!(
            string,
            it_lists_file = string::with_s(c"instance-type-checker-lists.h".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::local!(it_lists_guard, IncludeGuardScope);
            IncludeGuardScope::construct(
                it_lists_guard,
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                &mut rt::scoped(string::new_copy(&raw const it_lists_file)).0,
            );
            let _it_lists_guard = rt::guard(it_lists_guard);
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#if !V8_USE_METAGEN\n".as_ptr(),
            );
            print_str((it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Pairs of (ClassName, INSTANCE_TYPE) for classes whose instance\n// type is unique to them (no subclasses share it).\n".as_ptr());
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define INSTANCE_TYPE_LIST_SINGLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                print_string((it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                    stringstream::str(t.p(), it_list_single);
                    t.live()
                });
            }
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            print_str((it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Pairs of (ClassName, INSTANCE_TYPE) for classes that have their\n// own instance type and whose subclasses share it.\n".as_ptr());
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define INSTANCE_TYPE_LIST_MULTIPLE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                print_string((it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                    stringstream::str(t.p(), it_list_multiple);
                    t.live()
                });
            }
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            print_str((it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// Triples of (ClassName, FIRST_TYPE, LAST_TYPE) for classes that\n// span a contiguous range of instance types.\n".as_ptr());
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#define INSTANCE_TYPE_LIST_RANGE(V) \\\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                print_string((it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                    stringstream::str(t.p(), it_list_range);
                    t.live()
                });
            }
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
            print_str(
                (it_lists_header as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"#endif  // !V8_USE_METAGEN\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            Self::write_file(
                this,
                {
                    add_copy(
                        t_2.p(),
                        {
                            add_copy_copy_str(t.p(), output_directory, c"/".as_ptr());
                            t.live()
                        },
                        &raw const it_lists_file,
                    );
                    t_2.live()
                },
                {
                    stringstream::str(t_3.p(), it_lists_header);
                    t_3.live()
                },
            );
        }
        GlobalContext::set_instance_types_initialized();
    }
}
