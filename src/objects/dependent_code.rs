// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/dependent-code-inl.h, src/objects/dependent-code.cc, src/objects/dependent-code.h

use crate::lib::ostream::{shl, shl_4};
use crate::src::base::bits::count_trailing_zeros32;
use crate::src::base::flags::{Flags, bitand_2};
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::eq_2;
use crate::src::copies::base::bits::count_trailing_zeros_u32;
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::ContextCell;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::{
    HeapObject, is_allocation_site_heap_object, is_context_cell_heap_object, is_map_heap_object,
    is_property_cell_heap_object, is_scope_info_heap_object,
};
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedUnion, make_weak};
use crate::src::objects::union::{MaybeObject, UnionContextCell};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::StdoutStream;
use rt::{Place as _, Ptr, Text as _};

/// Dependent code is conceptually the list of {Code, DependencyGroup} tuples
/// associated with an object, where the dependency group is a reason that could
/// lead to a deopt of the corresponding code.
///
/// Implementation details: DependentCode is a weak array list containing
/// entries, where each entry consists of a (weak) Code object and the
/// DependencyGroups bitset as a Smi.
///
/// Note the underlying weak array list currently never shrinks physically (the
/// contents may shrink).
/// TODO(jgruber): Consider adding physical shrinking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DependentCode {
    pub base: WeakArrayList,
}

rt::derives!(DependentCode, base: WeakArrayList);

pub type DependencyGroup = u32;
impl DependentCode {
    /// Group of code objects that embed a transition to this map, and depend on
    /// being deoptimized when the transition is replaced by a new version.
    pub const TRANSITION_GROUP: DependencyGroup = 1 << 0;
    /// Group of code objects that omit run-time prototype checks for prototypes
    /// described by this map. The group is deoptimized whenever the following
    /// conditions hold, possibly invalidating the assumptions embedded in the
    /// code:
    /// a) A fast-mode object described by this map changes shape (and
    /// transitions to a new map), or
    /// b) A dictionary-mode prototype described by this map changes shape, the
    /// const-ness of one of its properties changes, or its [[Prototype]]
    /// changes (only the latter causes a transition).
    pub const PROTOTYPE_CHECK_GROUP: DependencyGroup = 1 << 1;
    /// Group of code objects that depends on global property values in property
    /// cells not being changed.
    pub const PROPERTY_CELL_CHANGED_GROUP: DependencyGroup = 1 << 2;
    /// Group of code objects that omit run-time checks for field(s) introduced
    /// by this map, i.e. for the field type.
    pub const FIELD_TYPE_GROUP: DependencyGroup = 1 << 3;
    pub const FIELD_CONST_GROUP: DependencyGroup = 1 << 4;
    pub const FIELD_REPRESENTATION_GROUP: DependencyGroup = 1 << 5;
    /// Group of code objects that omit run-time type checks for initial maps of
    /// constructors.
    pub const INITIAL_MAP_CHANGED_GROUP: DependencyGroup = 1 << 6;
    /// Group of code objects that depend on element transition information in
    /// AllocationSites not being changed.
    pub const ALLOCATION_SITE_TRANSITION_CHANGED_GROUP: DependencyGroup = 1 << 7;
    /// Group of code objects that depend on a slot side table property of
    /// a ScriptContext not being changed.
    pub const CONTEXT_CELL_CHANGED_GROUP: DependencyGroup = 1 << 8;
    /// Group of code objects that depend on particular context's extension
    /// slot to be empty.
    pub const EMPTY_CONTEXT_EXTENSION_GROUP: DependencyGroup = 1 << 9;

    pub const EMPTY_DEPENDENT_CODE: RootIndex = RootIndex::EmptyWeakArrayList;

    /// Constants exposed for tests.
    /// {code: weak InstructionStream, groups: Smi}.
    pub const SLOTS_PER_ENTRY: i32 = 2;

    pub const CODE_SLOT_OFFSET: i32 = 0;

    pub const GROUPS_SLOT_OFFSET: i32 = 1;
}

#[inline]
pub unsafe fn bitnot(val: DependencyGroup) -> Flags<u32, u32, u32> { Flags::from_flag(val).bitnot() }

impl DependentCode {
    pub unsafe fn deoptimize_dependency_groups_tagged_allocation_site(
        isolate: Ptr<Isolate>,
        object: Tagged<AllocationSite>,
        groups: Flags<u32, u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        // DCHECK(!HeapLayout::in_any_shared_space(object) && !HeapLayout::in_read_only_space(object));
        object.dependent_code().deoptimize_dependency_groups(isolate, groups);
    }

    pub unsafe fn deoptimize_dependency_groups_tagged_context_cell(
        isolate: Ptr<Isolate>,
        object: Tagged<ContextCell>,
        groups: Flags<u32, u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        // DCHECK(!HeapLayout::in_any_shared_space(object) && !HeapLayout::in_read_only_space(object));
        object.dependent_code().deoptimize_dependency_groups(isolate, groups);
    }

    pub unsafe fn deoptimize_dependency_groups_tagged_map(
        isolate: Ptr<Isolate>,
        object: Tagged<Map>,
        groups: Flags<u32, u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        // DCHECK(!HeapLayout::in_any_shared_space(object) && !HeapLayout::in_read_only_space(object));
        object.dependent_code().deoptimize_dependency_groups(isolate, groups);
    }

    pub unsafe fn deoptimize_dependency_groups_tagged_property_cell(
        isolate: Ptr<Isolate>,
        object: Tagged<PropertyCell>,
        groups: Flags<u32, u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        // DCHECK(!HeapLayout::in_any_shared_space(object) && !HeapLayout::in_read_only_space(object));
        object.dependent_code().deoptimize_dependency_groups(isolate, groups);
    }

    pub unsafe fn deoptimize_dependency_groups_tagged_scope_info(
        isolate: Ptr<Isolate>,
        object: Tagged<ScopeInfo>,
        groups: Flags<u32, u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        // DCHECK(!HeapLayout::in_any_shared_space(object) && !HeapLayout::in_read_only_space(object));
        object.dependent_code().deoptimize_dependency_groups(isolate, groups);
    }

    /// Get/Set {object}'s {DependentCode}.
    pub unsafe fn get_dependent_code(object: TaggedUnion<UnionContextCell>) -> Tagged<Self> {
        if is_map_heap_object(object.base) {
            return cast::<Map, UnionContextCell, _, Tagged<Map>>(object).dependent_code();
        } else if is_property_cell_heap_object(object.base) {
            return cast::<PropertyCell, UnionContextCell, _, Tagged<PropertyCell>>(object).dependent_code();
        } else if is_allocation_site_heap_object(object.base) {
            return cast::<AllocationSite, UnionContextCell, _, Tagged<AllocationSite>>(object).dependent_code();
        } else if is_context_cell_heap_object(object.base) {
            return cast::<ContextCell, UnionContextCell, _, Tagged<ContextCell>>(object).dependent_code();
        } else if is_scope_info_heap_object(object.base) {
            return cast::<ScopeInfo, UnionContextCell, _, Tagged<ScopeInfo>>(object).dependent_code();
        }
        unreachable!()
    }

    pub unsafe fn set_dependent_code(
        object: DirectHandle<UnionContextCell, Handle<UnionContextCell>>,
        dep: DirectHandle<Self>,
    ) {
        if is_map_heap_object(object.deref_2().base) {
            cast::<Map, UnionContextCell, _, DirectHandle<Map>>(object)
                .set_dependent_code(dep.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if is_property_cell_heap_object(object.deref_2().base) {
            cast::<PropertyCell, UnionContextCell, _, DirectHandle<PropertyCell>>(object)
                .set_dependent_code(dep.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if is_allocation_site_heap_object(object.deref_2().base) {
            cast::<AllocationSite, UnionContextCell, _, DirectHandle<AllocationSite>>(object)
                .set_dependent_code(dep.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if is_context_cell_heap_object(object.deref_2().base) {
            cast::<ContextCell, UnionContextCell, _, DirectHandle<ContextCell>>(object)
                .set_dependent_code(dep.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if is_scope_info_heap_object(object.deref_2().base) {
            cast::<ScopeInfo, UnionContextCell, _, DirectHandle<ScopeInfo>>(object)
                .set_dependent_code(dep.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            unreachable!();
        }
    }
}

pub unsafe fn print_dependency_groups(groups: Flags<u32, u32, u32>) {
    while groups.to_mask_type() != 0 {
        let group = 1i32.wrapping_shl(count_trailing_zeros_u32(groups.to_mask_type())) as DependencyGroup;
        {
            rt::object!(t = StdoutStream::construct());
            shl_4(t, DependentCode::dependency_group_name(group));
        }
        groups.bitand_assign_flags(bitnot(group));
        if groups.to_mask_type() != 0 {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(t, Ptr::new(rt::literal(b",\0")));
        }
    }
}

impl DependentCode {
    pub unsafe fn install_dependency(
        isolate: Ptr<Isolate>,
        code: Handle_2<Code>,
        object: Handle<UnionContextCell>,
        groups: Flags<u32, u32, u32>,
    ) {
        if V8_FLAGS.trace_compilation_dependencies.to_value() {
            {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 14>(
                    shl_4(
                        shl::<_, 7>(
                            shl_4(shl::<_, 27>(t, Ptr::new(rt::literal(b"Installing dependency of [\0"))), code),
                            Ptr::new(rt::literal(b"] on [\0")),
                        ),
                        object,
                    ),
                    Ptr::new(rt::literal(b"] in groups [\0")),
                );
            }
            print_dependency_groups(groups);
            rt::object!(t = StdoutStream::construct());
            shl::<_, 3>(t, Ptr::new(rt::literal(b"]\n\0")));
        }
        let old_deps = Handle_2::with_object(Self::get_dependent_code(object.deref_2()), isolate);
        let new_deps = Self::insert_weak_code(isolate, old_deps, groups, DirectHandle::from_handle(code));
        // Update the list head if necessary.
        if !new_deps.is_identical_to(old_deps) {
            Self::set_dependent_code(DirectHandle::from_handle(object), new_deps);
        }
    }

    pub unsafe fn insert_weak_code(
        isolate: Ptr<Isolate>,
        mut entries: Handle_2<Self>,
        groups: Flags<u32, u32, u32>,
        code: DirectHandle<Code>,
    ) -> DirectHandle<Self> {
        if eq_2(entries.length(), entries.capacity()) {
            // We'd have to grow - try to compact first. iterate_and_compact would load
            // all the code objects, which only matter to its callback.
            let old_length = *Ptr::to(&mut entries.length()).value_move();
            let mut length = old_length;
            let mut i = (length as i32).wrapping_sub(Self::SLOTS_PER_ENTRY);
            while i >= 0 {
                if entries.get((i + Self::CODE_SLOT_OFFSET) as u32).is_cleared_weak() {
                    length = entries.fill_entry_from_back(i, length as i32) as u32;
                }
                i -= Self::SLOTS_PER_ENTRY;
            }
            if length != old_length {
                entries.set_length(length);
            }
        }
        // As the Code object lives outside of the sandbox in trusted space, we need
        // to use its in-sandbox wrapper object here.
        let code_slot = MaybeObjectDirectHandle::with_object_tagged_code_wrapper(make_weak(code.wrapper()), isolate);
        entries = cast::<Self, WeakArrayList, _, Handle_2<Self>>(WeakArrayList::add_to_end_with_value2(
            isolate,
            Handle_2::from_handle(entries),
            code_slot,
            Smi::from_int(groups.to_mask_type() as i32),
        ));
        DirectHandle::from_handle(entries)
    }

    /// The callback is called for all non-cleared entries, and should return true
    /// iff the current entry should be cleared. The Function template argument
    /// must be of type: bool (Tagged<Code>, DependencyGroups).
    pub unsafe fn iterate_and_compact(
        &self,
        isolate: IsolateForSandbox,
        fn_: impl Fn(Tagged<Code>, Flags<u32, u32, u32>) -> bool + Copy,
    ) {
        let mut len = *Ptr::to(&mut self.length()).value_move();
        if len == 0 {
            return;
        }
        // We compact during traversal, thus use a somewhat custom loop construct:
        //
        // - Loop back-to-front s.t. trailing cleared entries can simply drop off
        //   the back of the list.
        // - Any cleared slots are filled from the back of the list.
        // TODO(375937549): Convert to uint32_t.
        let mut i = (len as i32).wrapping_sub(Self::SLOTS_PER_ENTRY);
        while i >= 0 {
            let obj = self.get((i + Self::CODE_SLOT_OFFSET) as u32);
            if obj.is_cleared_weak() {
                len = self.fill_entry_from_back(i, len as i32) as u32;
                i -= Self::SLOTS_PER_ENTRY;
                continue;
            }
            if fn_(
                cast::<CodeWrapper, HeapObject, _, Tagged<CodeWrapper>>(obj.get_heap_object_assume_weak_weak())
                    .code(isolate),
                Flags::<u32, u32, u32>::with_mask(
                    self.get(i.wrapping_add(Self::GROUPS_SLOT_OFFSET) as u32).to_smi().value() as u32,
                ),
            ) {
                len = self.fill_entry_from_back(i, len as i32) as u32;
            }
            i = i.wrapping_sub(Self::SLOTS_PER_ENTRY);
        }
        self.set_length(len);
    }

    pub unsafe fn mark_code_for_deoptimization(
        &self,
        isolate: Ptr<Isolate>,
        mut deopt_groups: Flags<u32, u32, u32>,
    ) -> bool {
        let mut marked_something = false;
        self.iterate_and_compact(IsolateForSandbox::from_isolate(isolate), {
            let deopt_groups = deopt_groups.p();
            let marked_something = marked_something.p();
            move |code: Tagged<Code>, groups: Flags<u32, u32, u32>| -> bool {
                if bitand_2(groups, *deopt_groups).to_mask_type() == 0 {
                    return false;
                }
                if !code.marked_for_deoptimization() {
                    // Pick a single group out of the applicable deopt groups, to use as the
                    // deopt reason. Only one group is reported to avoid string concatenation.
                    let first_group = 1i32
                        .wrapping_shl(count_trailing_zeros32(bitand_2(groups, *deopt_groups).to_mask_type()))
                        as DependencyGroup;
                    code.set_marked_for_deoptimization_isolate(
                        isolate,
                        Self::dependency_group_to_lazy_deopt_reason(first_group),
                    );
                    *marked_something.m() = true;
                }
                true
            }
        });
        marked_something
    }

    /// Fills the given entry with the last non-cleared entry in this list, and
    /// returns the new length after the last non-cleared entry has been moved.
    pub unsafe fn fill_entry_from_back(&self, index: i32, length: i32) -> i32 {
        rt::dcheck!(index % 2 == 0);
        rt::dcheck!(length % 2 == 0);
        let mut i = length.wrapping_sub(Self::SLOTS_PER_ENTRY);
        while i > index {
            'next: {
                let obj = self.get((i + Self::CODE_SLOT_OFFSET) as u32);
                if obj.is_cleared_weak() {
                    break 'next;
                }
                self.set_maybe_object(
                    (index + Self::CODE_SLOT_OFFSET) as u32,
                    obj,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                self.set(
                    (index + Self::GROUPS_SLOT_OFFSET) as u32,
                    cast::<Smi, MaybeObject, _, _>(self.get(i.wrapping_add(Self::GROUPS_SLOT_OFFSET) as u32)),
                );
                return i;
            }
            i = i.wrapping_sub(Self::SLOTS_PER_ENTRY);
        }
        // No non-cleared entry found.
        index
    }

    pub unsafe fn deoptimize_dependency_groups(&self, isolate: Ptr<Isolate>, groups: Flags<u32, u32, u32>) {
        let marked_something = self.mark_code_for_deoptimization(isolate, groups);
        if marked_something {
            // DCHECK(AllowCodeDependencyChange::is_allowed());
            Deoptimizer::deoptimize_marked_code(isolate);
        }
    }

    pub unsafe fn empty_dependent_code(roots: Ptr<ReadOnlyRoots>) -> Tagged<Self> {
        cast::<Self, ReadOnly<WeakArrayList>, _, _>(roots.empty_weak_array_list())
    }

    pub unsafe fn dependency_group_name(group: DependencyGroup) -> Ptr<i8> {
        match group {
            Self::TRANSITION_GROUP => return c"transition".p(),
            Self::PROTOTYPE_CHECK_GROUP => return c"prototype-check".p(),
            Self::PROPERTY_CELL_CHANGED_GROUP => return c"property-cell-changed".p(),
            Self::FIELD_CONST_GROUP => return c"field-const".p(),
            Self::FIELD_TYPE_GROUP => return c"field-type".p(),
            Self::FIELD_REPRESENTATION_GROUP => return c"field-representation".p(),
            Self::INITIAL_MAP_CHANGED_GROUP => return c"initial-map-changed".p(),
            Self::ALLOCATION_SITE_TRANSITION_CHANGED_GROUP => return c"allocation-site-transition-changed".p(),
            Self::CONTEXT_CELL_CHANGED_GROUP => return c"script-context-slot-property-changed".p(),
            Self::EMPTY_CONTEXT_EXTENSION_GROUP => return c"empty-context-extension".p(),
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn dependency_group_to_lazy_deopt_reason(group: DependencyGroup) -> LazyDeoptimizeReason {
        match group {
            Self::TRANSITION_GROUP => return LazyDeoptimizeReason::MapDeprecated,
            Self::PROTOTYPE_CHECK_GROUP => return LazyDeoptimizeReason::PrototypeChange,
            Self::PROPERTY_CELL_CHANGED_GROUP => return LazyDeoptimizeReason::PropertyCellChange,
            Self::FIELD_CONST_GROUP => return LazyDeoptimizeReason::FieldTypeConstChange,
            Self::FIELD_TYPE_GROUP => return LazyDeoptimizeReason::FieldTypeChange,
            Self::FIELD_REPRESENTATION_GROUP => return LazyDeoptimizeReason::FieldRepresentationChange,
            Self::INITIAL_MAP_CHANGED_GROUP => return LazyDeoptimizeReason::InitialMapChange,
            Self::ALLOCATION_SITE_TRANSITION_CHANGED_GROUP => {
                return LazyDeoptimizeReason::AllocationSiteTransitionChange;
            }
            Self::CONTEXT_CELL_CHANGED_GROUP => return LazyDeoptimizeReason::ContextCellChange,
            Self::EMPTY_CONTEXT_EXTENSION_GROUP => return LazyDeoptimizeReason::EmptyContextExtensionChange,
            _ => {}
        }
        unreachable!()
    }
}
