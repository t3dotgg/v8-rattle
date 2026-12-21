// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/instance-type-generator.cc

use crate::include::v8_maybe::NewWithZone;
use crate::lib::functional::less;
use crate::lib::map::{
    MapInstanceTypeTree, MapIteratorInstanceTypeTreeI32, MapIteratorInstanceTypeTreeInstanceTypeTree,
    MultimapInstanceTypeTree, ne,
};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, make_unique_with_args_4, unique_ptr};
use crate::lib::optional::{OptionalMoveBaseI32Pair, optional, optional_2};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_string, add_string_copy, add_string_string_copy, string};
use crate::lib::unordered_map::UnorderedMapInstanceTypeTree;
use crate::lib::utility::{PairI32ConstInstanceTypeTree, PairInstanceTypeTree, make_pair, pair};
use crate::lib::vector::{VectorDeclarable, VectorInstanceTypeTree};
use crate::src::torque::ast::InstanceTypeConstraints;
use crate::src::torque::declarable::TypeAlias;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::implementation_visitor::ImplementationVisitor;
use crate::src::torque::source_positions::print_source_position;
use crate::src::torque::types::{ClassType, Type};
use crate::src::torque::utils::{
    IncludeGuardScope, MessageBuilder, capify_string_with_underscores, error_2, error_with_4_args, error_with_6_args,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Contains all necessary state for a single class type during the process of
/// assigning instance types, and provides a convenient way to access the list of
/// types that inherit from this one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceTypeTree {
    pub type_: Ptr<ClassType>,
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
    pub unsafe fn destroy(&self) { self.children.destroy_4(); }

    #[inline]
    pub unsafe fn new(type_: Ptr<ClassType>) -> Self {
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

rt::forward!(InstanceTypeTree as NewWithZone<Ptr<ClassType>, false, (), (), (), false>: new(type_: Ptr<ClassType>) -> Self = Self::new);

/// Assembles all class types into a tree, but doesn't yet attempt to assign
/// instance types for them.
pub unsafe fn build_instance_type_tree() -> unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> {
    // First, build InstanceTypeTree instances for every class but don't try to
    // attach them to their subclasses yet.
    rt::scoped!(UnorderedMapInstanceTypeTree, map_by_type = UnorderedMapInstanceTypeTree::new());
    rt::scoped!(VectorInstanceTypeTree, unparented_types = VectorInstanceTypeTree::new());
    let range: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
    for p in rt::each(range.begin().__i, range.end().__i) {
        let alias: Ptr<TypeAlias> = TypeAlias::dynamic_cast(p.get());
        if !alias.is_null() {
            let type_: Ptr<Type> = rt::ok!(alias.type_());
            let class_type: Ptr<ClassType> = ClassType::dynamic_cast(type_.cast());
            if class_type.is_null() {
                continue;
            }
            let map_slot: Ptr<Ptr<InstanceTypeTree>> = map_by_type.index_copy_4(class_type.p());
            if !(*map_slot).is_null() {
                // We already encountered this type.
                continue;
            }
            rt::scoped!(unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>, type_tree = make_unique_with_args_4::<InstanceTypeTree, _>(class_type));
            *map_slot.m() = type_tree.get();
            unparented_types.push_back_move_3(type_tree.p());
        }
    }
    // Second, assemble them all into a tree following the inheritance hierarchy.
    let mut root: unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> =
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new();
    let _root = rt::guard(root.p());
    for type_tree in rt::each(unparented_types.begin_mut().__i, unparented_types.end_mut().__i) {
        let parent: Ptr<ClassType> = type_tree.arrow().type_.get_super_class();
        if parent.is_null() {
            if !eq_unique_ptr(root, Ptr::null()) {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error_with_4_args::<Ptr<string>, [i8; 43], string, [i8; 6], string>(
                            t.p(),
                            Ptr::new(rt::literal(b"Expected only one root class type. Found: \0")),
                            root.arrow().type_.name(),
                            Ptr::new(rt::literal(b" and \0")),
                            type_tree.arrow().type_.name(),
                        );
                        t.live()
                    })
                    .position(type_tree.arrow().type_.get_position());
                }
            }
            root.assign_move::<(), (), ()>(type_tree);
        } else {
            (*map_by_type.index_copy_4(parent.p())).children.push_back_move_3(type_tree);
        }
    }
    core::mem::forget(_root);
    root
}

/// Propagates constraints about instance types from children to their parents.
pub unsafe fn propagate_instance_type_constraints(root: Ptr<InstanceTypeTree>) {
    for child in rt::each(root.children.begin_mut().__i, root.children.end_mut().__i) {
        propagate_instance_type_constraints(child.get());
        if child.arrow().start < root.start {
            root.m().start = child.arrow().start;
        }
        if child.arrow().end > root.end {
            root.m().end = child.arrow().end;
        }
        root.m().num_values = root.num_values.wrapping_add(child.arrow().num_values);
    }
    let constraints: Ptr<InstanceTypeConstraints> = root.type_.get_instance_type_constraints();
    if !root.type_.is_abstract() && !root.type_.has_same_instance_type_as_parent() {
        root.m().num_own_values = 1;
    }
    root.m().num_values = root.num_values.wrapping_add(root.num_own_values);
    if constraints.num_flags_bits != -1 {
        // Children won't get any types assigned; must be done manually in C++.
        root.children.clear_3();
        root.m().num_values = 1i32.wrapping_shl(constraints.num_flags_bits as u32);
        root.m().num_own_values = root.num_values;
        root.m().start = 0;
        root.m().end = root.num_values.wrapping_sub(1);
    }
    if constraints.value != -1 {
        if root.num_own_values != 1 {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_2::<Ptr<string>, 50, string>(
                        t.p(),
                        Ptr::new(rt::literal(b"Instance type value requested for abstract class \0")),
                        root.type_.name(),
                    );
                    t.live()
                })
                .position(root.type_.get_position());
            }
        }
        root.m().value = constraints.value;
        if constraints.value < root.start {
            root.m().start = constraints.value;
        }
        if constraints.value > root.end {
            root.m().end = constraints.value;
        }
    }
}

/// Assigns values for the type itself, not including any children. Returns the
/// next available value.
pub unsafe fn select_own_values(root: Ptr<InstanceTypeTree>, start_value: i32) -> i32 {
    if root.value == -1 {
        root.m().value = start_value;
    } else if root.value < start_value {
        {
            rt::temp!(t, MessageBuilder);
            ({
                error_with_4_args::<Ptr<string>, [i8; 32], _, [i8; 5], string>(
                    t.p(),
                    Ptr::new(rt::literal(b"Failed to assign instance type \0")),
                    root.value.p(),
                    Ptr::new(rt::literal(b" to \0")),
                    root.type_.name(),
                );
                t.live()
            })
            .position(root.type_.get_position());
        }
    }
    root.value.wrapping_add(root.num_own_values)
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
    pub unsafe fn call(self, a: Ptr<InstanceTypeTree>, b: Ptr<InstanceTypeTree>) -> bool {
        if a.num_values > b.num_values {
            true
        } else if a.num_values < b.num_values {
            false
        } else {
            rt::zeroed!(less<string>).call(a.type_.name(), b.type_.name())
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
    destination: Ptr<VectorInstanceTypeTree>,
) -> i32 {
    let _root = rt::guard(root.p());
    if root.arrow().start < start_value {
        {
            rt::temp!(t, MessageBuilder);
            ({
                error_with_4_args::<Ptr<string>, [i8; 32], _, [i8; 5], string>(
                    t.p(),
                    Ptr::new(rt::literal(b"Failed to assign instance type \0")),
                    root.arrow().start.p(),
                    Ptr::new(rt::literal(b" to \0")),
                    root.arrow().type_.name(),
                );
                t.live()
            })
            .position(root.arrow().type_.get_position());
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
    constrained_children_by_start.construct();
    let _constrained_children_by_start = rt::guard(constrained_children_by_start);
    // Using std::map because you can't std::move out of a std::set until C++17.
    rt::local!(unconstrained_children_by_size, MapInstanceTypeTree);
    unconstrained_children_by_size.construct();
    let _unconstrained_children_by_size = rt::guard(unconstrained_children_by_size);
    let range = root.arrow().children.p();
    for child in rt::each(range.begin_mut().__i, range.end_mut().__i) {
        if child.arrow().type_.is_highest_instance_type_within_parent() {
            if highest_child.to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error_with_6_args::<
                            Ptr<string>,
                            Ptr<string>,
                            [i8; 56],
                            string,
                            [i8; 6],
                            string,
                            [i8; 32],
                            string,
                        >(
                            t.p(),
                            Ptr::new(rt::literal(b"Two classes requested to be the highest instance type: \0")),
                            highest_child.arrow().type_.name(),
                            Ptr::new(rt::literal(b" and \0")),
                            child.arrow().type_.name(),
                            Ptr::new(rt::literal(b" within range for parent class \0")),
                            root.arrow().type_.name(),
                        );
                        t.live()
                    })
                    .position(child.arrow().type_.get_position());
                }
            }
            if child.arrow().type_.is_lowest_instance_type_within_parent() {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error_2::<Ptr<string>, 86, string>(t.p(), Ptr::new(rt::literal(b"Class requested to be both highest and lowest instance type within its parent range: \0")), child.arrow().type_.name());
                        t.live()
                    }).position(child.arrow().type_.get_position());
                }
            }
            highest_child.assign_move::<(), (), ()>(child);
        } else if child.arrow().type_.is_lowest_instance_type_within_parent() {
            if lowest_child.to_bool() {
                {
                    rt::temp!(t, MessageBuilder);
                    ({
                        error_with_6_args::<
                            Ptr<string>,
                            Ptr<string>,
                            [i8; 55],
                            string,
                            [i8; 6],
                            string,
                            [i8; 32],
                            string,
                        >(
                            t.p(),
                            Ptr::new(rt::literal(b"Two classes requested to be the lowest instance type: \0")),
                            lowest_child.arrow().type_.name(),
                            Ptr::new(rt::literal(b" and \0")),
                            child.arrow().type_.name(),
                            Ptr::new(rt::literal(b" within range for parent class \0")),
                            root.arrow().type_.name(),
                        );
                        t.live()
                    })
                    .position(child.arrow().type_.get_position());
                }
            }
            lowest_child.assign_move::<(), (), ()>(child);
        } else if child.arrow().start > child.arrow().end {
            unconstrained_children_by_size.insert_pair_pair_2(Ptr::to(
                &mut rt::scoped(make_pair::<
                    Ptr<InstanceTypeTree>,
                    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
                    Ptr<InstanceTypeTree>,
                    _,
                    Ptr<InstanceTypeTree>,
                    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
                >(child.get(), child))
                .0,
            ));
        } else {
            constrained_children_by_start.insert(Ptr::to(
                &mut rt::scoped(make_pair::<
                    Ptr<i32>,
                    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
                    _,
                    _,
                    i32,
                    unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
                >(child.arrow().start, child))
                .0,
            ));
        }
    }
    root.arrow().children.clear_3();
    let mut own_type_pending = root.arrow().num_own_values > 0;
    // Second, iterate and place the children in ascending order.
    if !eq_unique_ptr(lowest_child, Ptr::null()) {
        start_value = solve_instance_type_constraints_with_start_value(
            unique_ptr::new_move(lowest_child.p()),
            start_value,
            root.arrow().children.p(),
        );
    }
    let begin: MapIteratorInstanceTypeTreeI32 = constrained_children_by_start.begin_mut();
    let end: MapIteratorInstanceTypeTreeI32 = constrained_children_by_start.end_mut();
    while ne(begin, end) {
        {
            let constrained_child_pair: Ptr<PairI32ConstInstanceTypeTree> = begin.deref();
            // Select the next constrained child type in ascending order.
            rt::scoped!(unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>, constrained_child = unique_ptr::new_move(constrained_child_pair.second.p()));
            // Try to place the root type before the constrained child type if it fits.
            if own_type_pending {
                if (root.arrow().value != -1 && root.arrow().value < constrained_child.arrow().start)
                    || (root.arrow().value == -1
                        && start_value.wrapping_add(root.arrow().num_own_values) <= constrained_child.arrow().start)
                {
                    start_value = select_own_values(root.get(), start_value);
                    own_type_pending = false;
                }
            }
            // Try to find any unconstrained children that fit before the constrained
            // one. This simple greedy algorithm just puts the biggest unconstrained
            // children in first, which might not fill the space as efficiently as
            // possible but is good enough for our needs.
            let mut it: MapIteratorInstanceTypeTreeInstanceTypeTree = unconstrained_children_by_size.begin_mut();
            while ne(it, unconstrained_children_by_size.end_mut()) {
                if it.arrow().second.arrow().num_values.wrapping_add(start_value) <= constrained_child.arrow().start {
                    start_value = solve_instance_type_constraints_with_start_value(
                        unique_ptr::new_move(it.arrow().second.p()),
                        start_value,
                        root.arrow().children.p(),
                    );
                    it = unconstrained_children_by_size.erase_tree_iterator(it);
                } else {
                    it.inc();
                }
            }
            // Place the constrained child type.
            start_value = solve_instance_type_constraints_with_start_value(
                unique_ptr::new_move(constrained_child.p()),
                start_value,
                root.arrow().children.p(),
            );
        }
        begin.inc();
    }
    if own_type_pending {
        start_value = select_own_values(root.get(), start_value);
        own_type_pending = false;
    }
    let begin_2: MapIteratorInstanceTypeTreeInstanceTypeTree = unconstrained_children_by_size.begin_mut();
    let end_2: MapIteratorInstanceTypeTreeInstanceTypeTree = unconstrained_children_by_size.end_mut();
    while ne(begin_2, end_2) {
        let child_pair: Ptr<PairInstanceTypeTree> = begin_2.deref();
        start_value = solve_instance_type_constraints_with_start_value(
            unique_ptr::new_move(child_pair.second.p()),
            start_value,
            root.arrow().children.p(),
        );
        begin_2.inc();
    }
    if !eq_unique_ptr(highest_child, Ptr::null()) {
        start_value = solve_instance_type_constraints_with_start_value(
            unique_ptr::new_move(highest_child.p()),
            start_value,
            root.arrow().children.p(),
        );
    }
    // Finally, set the range for this class to include all placed subclasses.
    root.arrow().m().end = start_value.wrapping_sub(1);
    root.arrow().m().start =
        if root.arrow().children.empty() { start_value } else { root.arrow().children.front_mut().arrow().start };
    if root.arrow().value != -1 && root.arrow().value < root.arrow().start {
        root.arrow().m().start = root.arrow().value;
    }
    root.arrow().m().num_values = root.arrow().end.wrapping_sub(root.arrow().start).wrapping_add(1);
    root.arrow().type_.initialize_instance_types(
        if root.arrow().value == -1 { optional_2::<i32>::new() } else { optional_2::from_value_2(root.arrow().value) },
        optional::<pair<i32, i32>, OptionalMoveBaseI32Pair>::from_value(
            make_pair::<Ptr<i32>, Ptr<i32>, _, _, i32, i32>(root.arrow().start, root.arrow().end),
        ),
    );
    if root.arrow().num_values > 0 {
        destination.push_back_move_3(root.p());
    }
    start_value
}

pub unsafe fn solve_instance_type_constraints(
    mut root: unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>,
) -> unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> {
    let _root = rt::guard(root.p());
    rt::scoped!(VectorInstanceTypeTree, destination = VectorInstanceTypeTree::new());
    solve_instance_type_constraints_with_start_value(unique_ptr::new_move(root.p()), 0, destination.p());
    if destination.empty() {
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::from_ptrrtcvoid(Ptr::null())
    } else {
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::new_move(destination.front_mut())
    }
}

pub unsafe fn assign_instance_types() -> unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> {
    let mut root: unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> = rt::ok!(build_instance_type_tree());
    let _root = rt::guard(root.p());
    if !eq_unique_ptr(root, Ptr::null()) {
        propagate_instance_type_constraints(root.get());
        root.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(solve_instance_type_constraints(unique_ptr::new_move(root.p()))).0,
        ));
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
    root: Ptr<InstanceTypeTree>,
    definitions: Ptr<ostream>,
    values: Ptr<ostream>,
    debug_reader_classes_single: Ptr<ostream>,
    debug_reader_classes_multiple: Ptr<ostream>,
    debug_reader_classes_range: Ptr<ostream>,
    it_list_single: Ptr<ostream>,
    it_list_multiple: Ptr<ostream>,
    it_list_range: Ptr<ostream>,
    indent: Ptr<string>,
) {
    let mut type_name = rt::room!(string);
    {
        rt::temp!(t, string);
        add_string(
            type_name.p(),
            {
                capify_string_with_underscores(t.p(), root.type_.name());
                t.live()
            },
            c"_TYPE".p(),
        );
    }
    let _type_name = rt::guard(type_name.p());
    rt::scoped!(string, inner_indent = string::new_copy(indent));
    // Every type gets FIRST_/LAST_ range markers, aliasing the sole value for
    // single-instance-type classes. Generated CSA references the range markers
    // unconditionally (see get_class_instance_type_range), so the single-vs-range
    // decision in DownCastForTorqueClass is made against the values in the
    // active instance-types.h (which may be metagen's, whose class hierarchy
    // can diverge from Torque's) instead of being baked in at Torque codegen
    // time.
    print_str(
        print_str(
            print_string(print_str(print_string(definitions, indent), c"V(FIRST_".p()), type_name.p()),
            c", ".p(),
        )
        .shl_i32(root.start),
        c") \\\n".p(),
    );
    if root.num_values > 1 {
        inner_indent.add_assign_2(c"  ".p());
    }
    if root.num_own_values == 1 {
        print_str(
            print_source_position(
                print_str(
                    print_str(
                        print_string(print_str(print_string(definitions, inner_indent.p()), c"V(".p()), type_name.p()),
                        c", ".p(),
                    )
                    .shl_i32(root.value),
                    c") /* ".p(),
                ),
                root.type_.get_position(),
            ),
            c" */\\\n".p(),
        );
        print_str(
            print_source_position(
                print_str(print_string(print_str(values, c"  V(".p()), type_name.p()), c") /* ".p()),
                root.type_.get_position(),
            ),
            c" */\\\n".p(),
        );
        if !root.type_.do_not_generate_instance_type_check() {
            if !root.type_.has_undefined_layout() {
                let sink: Ptr<ostream> =
                    if root.num_values == 1 { debug_reader_classes_single } else { debug_reader_classes_multiple };
                print_str(
                    print_source_position(
                        print_str(
                            print_string(
                                print_str(print_string(print_str(sink, c"  V(".p()), root.type_.name()), c", ".p()),
                                type_name.p(),
                            ),
                            c") /* ".p(),
                        ),
                        root.type_.get_position(),
                    ),
                    c" */ \\\n".p(),
                );
            }
            let it_sink: Ptr<ostream> = if root.num_values == 1 { it_list_single } else { it_list_multiple };
            print_str(
                print_source_position(
                    print_str(
                        print_string(
                            print_str(print_string(print_str(it_sink, c"  V(".p()), root.type_.name()), c", ".p()),
                            type_name.p(),
                        ),
                        c") /* ".p(),
                    ),
                    root.type_.get_position(),
                ),
                c" */ \\\n".p(),
            );
        }
    }
    for child in rt::each(root.children.begin_mut().__i, root.children.end_mut().__i) {
        print_instance_types(
            child.get(),
            definitions,
            values,
            debug_reader_classes_single,
            debug_reader_classes_multiple,
            debug_reader_classes_range,
            it_list_single,
            it_list_multiple,
            it_list_range,
            inner_indent.p(),
        );
    }
    // We can't emit LAST_STRING_TYPE because it's not a valid flags
    // combination. So if the class type has multiple own values, which only
    // happens when using ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE, then omit
    // the end marker.
    if root.num_own_values <= 1 {
        print_str(
            print_str(
                print_string(print_str(print_string(definitions, indent), c"V(LAST_".p()), type_name.p()),
                c", ".p(),
            )
            .shl_i32(root.end),
            c") \\\n".p(),
        );
    }
    if root.num_values > 1 {
        // Only output the instance type range for things other than the root type.
        if !root.type_.get_super_class().is_null() && !root.type_.do_not_generate_instance_type_check() {
            if !root.type_.has_undefined_layout() {
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(print_str(debug_reader_classes_range, c"  V(".p()), root.type_.name()),
                                    c", FIRST_".p(),
                                ),
                                type_name.p(),
                            ),
                            c", LAST_".p(),
                        ),
                        type_name.p(),
                    ),
                    c") \\\n".p(),
                );
            }
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(it_list_range, c"  V(".p()), root.type_.name()),
                                c", FIRST_".p(),
                            ),
                            type_name.p(),
                        ),
                        c", LAST_".p(),
                    ),
                    type_name.p(),
                ),
                c") \\\n".p(),
            );
        }
    }
}

impl ImplementationVisitor {
    pub unsafe fn generate_instance_types(&self, output_directory: Ptr<string>) {
        rt::scoped!(unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>, instance_types = rt::ok!(assign_instance_types()));
        rt::local!(assigned_instance_types, stringstream);
        assigned_instance_types.construct();
        let _assigned_instance_types = rt::guard(assigned_instance_types);
        rt::local!(values_list, stringstream);
        values_list.construct();
        let _values_list = rt::guard(values_list);
        rt::local!(debug_reader_classes_single, stringstream);
        debug_reader_classes_single.construct();
        let _debug_reader_classes_single = rt::guard(debug_reader_classes_single);
        rt::local!(debug_reader_classes_multiple, stringstream);
        debug_reader_classes_multiple.construct();
        let _debug_reader_classes_multiple = rt::guard(debug_reader_classes_multiple);
        rt::local!(debug_reader_classes_range, stringstream);
        debug_reader_classes_range.construct();
        let _debug_reader_classes_range = rt::guard(debug_reader_classes_range);
        rt::local!(it_list_single, stringstream);
        it_list_single.construct();
        let _it_list_single = rt::guard(it_list_single);
        rt::local!(it_list_multiple, stringstream);
        it_list_multiple.construct();
        let _it_list_multiple = rt::guard(it_list_multiple);
        rt::local!(it_list_range, stringstream);
        it_list_range.construct();
        let _it_list_range = rt::guard(it_list_range);
        if !eq_unique_ptr(instance_types, Ptr::null()) {
            print_instance_types(
                instance_types.get(),
                assigned_instance_types.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                values_list.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                debug_reader_classes_single.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                debug_reader_classes_multiple.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                debug_reader_classes_range.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                it_list_single.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                it_list_multiple.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                it_list_range.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                Ptr::to(&mut rt::scoped(string::with_value(c"  ".p(), rt::zeroed!(allocator<i8>))).0),
            );
        }
        // Emit `torque-generated/instance-types.h`: IT enum + IT-name list. Pure
        // IT concern; consumed via src/objects/instance-types-gen.h's forwarder
        // when V8_USE_METAGEN is 0.
        rt::local!(header, stringstream);
        header.construct();
        let _header = rt::guard(header);
        rt::scoped!(string, file_name = string::with_value(c"instance-types.h".p(), rt::zeroed!(allocator<i8>)));
        {
            rt::local!(guard, IncludeGuardScope);
            guard.construct(
                header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                Ptr::to(&mut rt::scoped(string::new_copy(file_name.p())).0),
            );
            let _guard = rt::guard(guard);
            print_str(
                header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"// Instance types for all classes except for those that use InstanceType as flags.\n".p(),
            );
            print_str(
                header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#define TORQUE_ASSIGNED_INSTANCE_TYPES(V) \\\n".p(),
            );
            {
                rt::temp!(t, string);
                print_string(header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    assigned_instance_types.str(t.p());
                    t.live()
                });
            }
            print_str(header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            print_str(
                header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"// Instance types for all classes except for those that use\n".p(),
            );
            print_str(
                header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"// InstanceType as flags.\n".p(),
            );
            print_str(
                header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#define TORQUE_ASSIGNED_INSTANCE_TYPE_LIST(V) \\\n".p(),
            );
            {
                rt::temp!(t, string);
                print_string(header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    values_list.str(t.p());
                    t.live()
                });
            }
            print_str(header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.write_file(
                {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            add_string_copy(t.p(), output_directory, c"/".p());
                            t.live()
                        },
                        file_name.p(),
                    );
                    t_2.live()
                },
                {
                    header.str(t_3.p());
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
        debug_classes_header.construct();
        let _debug_classes_header = rt::guard(debug_classes_header);
        rt::scoped!(
            string,
            debug_classes_file = string::with_value(c"debug-reader-classes-list.h".p(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::local!(debug_classes_guard, IncludeGuardScope);
            debug_classes_guard.construct(
                debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                Ptr::to(&mut rt::scoped(string::new_copy(debug_classes_file.p())).0),
            );
            let _debug_classes_guard = rt::guard(debug_classes_guard);
            print_str(debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"// Pairs of (ClassName, INSTANCE_TYPE) for classes that have a\n// Torque body and a single corresponding instance type. The\n// INSTANCE_TYPE symbols resolve via the IT enum provided by\n// instance-types-gen.h (which forwards to metagen's emission\n// by default).\n".p());
            print_str(
                debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#define TORQUE_DEBUG_READER_CLASSES_SINGLE(V) \\\n".p(),
            );
            {
                rt::temp!(t, string);
                print_string(debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    debug_reader_classes_single.str(t.p());
                    t.live()
                });
            }
            print_str(debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            print_str(
                debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"// Same, for classes whose IT is also held by subclasses.\n".p(),
            );
            print_str(
                debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#define TORQUE_DEBUG_READER_CLASSES_MULTIPLE(V) \\\n".p(),
            );
            {
                rt::temp!(t, string);
                print_string(debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    debug_reader_classes_multiple.str(t.p());
                    t.live()
                });
            }
            print_str(debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            print_str(debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"// Triples of (ClassName, FIRST_TYPE, LAST_TYPE) for classes with\n// a Torque body that span a contiguous IT range.\n".p());
            print_str(
                debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#define TORQUE_DEBUG_READER_CLASSES_RANGE(V) \\\n".p(),
            );
            {
                rt::temp!(t, string);
                print_string(debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    debug_reader_classes_range.str(t.p());
                    t.live()
                });
            }
            print_str(debug_classes_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.write_file(
                {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            add_string_copy(t.p(), output_directory, c"/".p());
                            t.live()
                        },
                        debug_classes_file.p(),
                    );
                    t_2.live()
                },
                {
                    debug_classes_header.str(t_3.p());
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
        it_lists_header.construct();
        let _it_lists_header = rt::guard(it_lists_header);
        rt::scoped!(
            string,
            it_lists_file = string::with_value(c"instance-type-checker-lists.h".p(), rt::zeroed!(allocator<i8>))
        );
        {
            rt::local!(it_lists_guard, IncludeGuardScope);
            it_lists_guard.construct(
                it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                Ptr::to(&mut rt::scoped(string::new_copy(it_lists_file.p())).0),
            );
            let _it_lists_guard = rt::guard(it_lists_guard);
            print_str(
                it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#if !V8_USE_METAGEN\n".p(),
            );
            print_str(it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"// Pairs of (ClassName, INSTANCE_TYPE) for classes whose instance\n// type is unique to them (no subclasses share it).\n".p());
            print_str(
                it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#define INSTANCE_TYPE_LIST_SINGLE(V) \\\n".p(),
            );
            {
                rt::temp!(t, string);
                print_string(it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    it_list_single.str(t.p());
                    t.live()
                });
            }
            print_str(it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            print_str(it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"// Pairs of (ClassName, INSTANCE_TYPE) for classes that have their\n// own instance type and whose subclasses share it.\n".p());
            print_str(
                it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#define INSTANCE_TYPE_LIST_MULTIPLE(V) \\\n".p(),
            );
            {
                rt::temp!(t, string);
                print_string(it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    it_list_multiple.str(t.p());
                    t.live()
                });
            }
            print_str(it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            print_str(it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"// Triples of (ClassName, FIRST_TYPE, LAST_TYPE) for classes that\n// span a contiguous range of instance types.\n".p());
            print_str(
                it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#define INSTANCE_TYPE_LIST_RANGE(V) \\\n".p(),
            );
            {
                rt::temp!(t, string);
                print_string(it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    it_list_range.str(t.p());
                    t.live()
                });
            }
            print_str(it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
            print_str(
                it_lists_header.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"#endif  // !V8_USE_METAGEN\n".p(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            self.write_file(
                {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            add_string_copy(t.p(), output_directory, c"/".p());
                            t.live()
                        },
                        it_lists_file.p(),
                    );
                    t_2.live()
                },
                {
                    it_lists_header.str(t_3.p());
                    t_3.live()
                },
            );
        }
        GlobalContext::set_instance_types_initialized();
    }
}
