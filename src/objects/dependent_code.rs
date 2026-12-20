// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/dependent-code-inl.h, src/objects/dependent-code.cc, src/objects/dependent-code.h

use crate::lib::ostream::{shl, shl_2};
use crate::lib::string::CharTraitsI8;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bits::count_trailing_zeros32;
use crate::src::base::flags::{FlagsFooEnum, bitand_3};
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::{StrongAlias, eq_2};
use crate::src::copies::base::bits::count_trailing_zeros_u32;
use crate::src::deoptimizer::deoptimize_reason::LazyDeoptimizeReason;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::objects::allocation_site;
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
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedSmi, TaggedUnion, TaggedWeakArrayListReadOnly,
    make_weak,
};
use crate::src::objects::union::{UnionHeapObject, UnionPropertyCell};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::StdoutStream;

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
pub unsafe fn bitnot(val: DependencyGroup) -> FlagsFooEnum { FlagsFooEnum::from_flag(val).bitnot() }

impl DependentCode {
    pub unsafe fn deoptimize_dependency_groups_tagged<ObjectT: Copy>(
        isolate: *mut Isolate,
        object: Tagged<ObjectT>,
        groups: FlagsFooEnum,
    ) where
        ObjectT: allocation_site::DependentCode,
    {
        // Shared objects are designed to never invalidate code.
        Self::deoptimize_dependency_groups(
            <ObjectT as allocation_site::DependentCode>::dependent_code(object.arrow()).arrow(),
            isolate,
            groups,
        );
    }

    /// The callback is called for all non-cleared entries, and should return true
    /// iff the current entry should be cleared. The Function template argument
    /// must be of type: bool (Tagged<Code>, DependencyGroups).
    pub unsafe fn iterate_and_compact<Function: Copy>(this: *mut Self, isolate: IsolateForSandbox, fn_: *const Function)
    where
        Function: Call,
    {
        let mut len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakArrayList::length(this as *const WeakArrayList));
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
            let obj = WeakArrayList::get(this as *const WeakArrayList, (i + Self::CODE_SLOT_OFFSET) as u32);
            if obj.base.is_cleared() {
                len = Self::fill_entry_from_back(this, i, len as i32) as u32;
                i -= Self::SLOTS_PER_ENTRY;
                continue;
            }
            if <Function as Call>::call(
                fn_,
                CodeWrapper::code(
                    cast::<TaggedHeapObject, Tagged<CodeWrapper>, CodeWrapper, HeapObject>(
                        obj.base.get_heap_object_assume_weak(),
                    )
                    .arrow(),
                    isolate,
                ),
                FlagsFooEnum::with_mask(
                    WeakArrayList::get(this as *const WeakArrayList, i.wrapping_add(Self::GROUPS_SLOT_OFFSET) as u32)
                        .base
                        .to_smi()
                        .value() as u32,
                ),
            ) {
                len = Self::fill_entry_from_back(this, i, len as i32) as u32;
            }
            i = i.wrapping_sub(Self::SLOTS_PER_ENTRY);
        }
        WeakArrayList::set_length(this as *mut WeakArrayList, len);
    }

    /// Get/Set {object}'s {DependentCode}.
    pub unsafe fn get_dependent_code(object: TaggedUnion<UnionPropertyCell>) -> Tagged<Self> {
        if is_map_heap_object(object.base) {
            return Map::dependent_code(
                cast::<TaggedUnion<UnionPropertyCell>, Tagged<Map>, Map, UnionPropertyCell>(object).arrow(),
            );
        } else if is_property_cell_heap_object(object.base) {
            return PropertyCell::dependent_code(
                cast::<TaggedUnion<UnionPropertyCell>, Tagged<PropertyCell>, PropertyCell, UnionPropertyCell>(object)
                    .arrow(),
            );
        } else if is_allocation_site_heap_object(object.base) {
            return AllocationSite::dependent_code(
                cast::<TaggedUnion<UnionPropertyCell>, Tagged<AllocationSite>, AllocationSite, UnionPropertyCell>(
                    object,
                )
                .arrow(),
            );
        } else if is_context_cell_heap_object(object.base) {
            return ContextCell::dependent_code(
                cast::<TaggedUnion<UnionPropertyCell>, Tagged<ContextCell>, ContextCell, UnionPropertyCell>(object)
                    .arrow(),
            );
        } else if is_scope_info_heap_object(object.base) {
            return ScopeInfo::dependent_code(
                cast::<TaggedUnion<UnionPropertyCell>, Tagged<ScopeInfo>, ScopeInfo, UnionPropertyCell>(object).arrow(),
            );
        }
        unreachable!()
    }

    pub unsafe fn set_dependent_code(object: DirectHandle<UnionPropertyCell>, dep: DirectHandle<Self>) {
        if is_map_heap_object(object.deref_2().base) {
            Map::set_dependent_code(
                cast::<DirectHandle<UnionPropertyCell>, DirectHandle<Map>, Map, UnionPropertyCell>(object)
                    .arrow()
                    .arrow()
                    .arrow(),
                dep.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if is_property_cell_heap_object(object.deref_2().base) {
            PropertyCell::set_dependent_code(
                cast::<DirectHandle<UnionPropertyCell>, DirectHandle<PropertyCell>, PropertyCell, UnionPropertyCell>(
                    object,
                )
                .arrow()
                .arrow()
                .arrow(),
                dep.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if is_allocation_site_heap_object(object.deref_2().base) {
            AllocationSite::set_dependent_code(cast::<DirectHandle<UnionPropertyCell>, DirectHandle<AllocationSite>, AllocationSite, UnionPropertyCell>(object).arrow().arrow().arrow(), dep.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else if is_context_cell_heap_object(object.deref_2().base) {
            ContextCell::set_dependent_code(
                cast::<DirectHandle<UnionPropertyCell>, DirectHandle<ContextCell>, ContextCell, UnionPropertyCell>(
                    object,
                )
                .arrow()
                .arrow()
                .arrow(),
                dep.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else if is_scope_info_heap_object(object.deref_2().base) {
            ScopeInfo::set_dependent_code(
                cast::<DirectHandle<UnionPropertyCell>, DirectHandle<ScopeInfo>, ScopeInfo, UnionPropertyCell>(object)
                    .arrow()
                    .arrow()
                    .arrow(),
                dep.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        } else {
            unreachable!();
        }
    }
}

pub unsafe fn print_dependency_groups(mut groups: FlagsFooEnum) {
    while groups.to_u32() != 0 {
        let group = 1i32.wrapping_shl(count_trailing_zeros_u32(groups.to_u32())) as DependencyGroup;
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            shl_2::<StdoutStream, *const i8, CharTraitsI8>(t.live(), DependentCode::dependency_group_name(group));
        }
        FlagsFooEnum::bitand_assign_flags(&raw mut groups, bitnot(group));
        if groups.to_u32() != 0 {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(t.live(), rt::literal(b",\0"));
            }
        }
    }
}

impl DependentCode {
    pub unsafe fn install_dependency(
        isolate: *mut Isolate,
        code: Handle<Code>,
        object: Handle<UnionPropertyCell>,
        groups: FlagsFooEnum,
    ) {
        if (*V8_FLAGS.p()).trace_compilation_dependencies.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 14>(
                    shl_2::<StdoutStream, Handle<UnionPropertyCell>, UnionPropertyCell>(
                        shl::<StdoutStream, 7>(
                            shl_2::<StdoutStream, Handle<Code>, Code>(
                                shl::<StdoutStream, 27>(t.live(), rt::literal(b"Installing dependency of [\0")),
                                code,
                            ),
                            rt::literal(b"] on [\0"),
                        ),
                        object,
                    ),
                    rt::literal(b"] in groups [\0"),
                );
            }
            print_dependency_groups(groups);
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 3>(t.live(), rt::literal(b"]\n\0"));
            }
        }
        let old_deps = Handle::<Self>::with_object(Self::get_dependent_code(object.deref_2()), isolate);
        let new_deps = Self::insert_weak_code(isolate, old_deps, groups, DirectHandle::<Code>::from_handle(code));
        // Update the list head if necessary.
        if !new_deps.is_identical_to::<Self>(old_deps) {
            Self::set_dependent_code(DirectHandle::<UnionPropertyCell>::from_handle(object), new_deps);
        }
    }

    pub unsafe fn insert_weak_code(
        isolate: *mut Isolate,
        mut entries: Handle<Self>,
        groups: FlagsFooEnum,
        code: DirectHandle<Code>,
    ) -> DirectHandle<Self> {
        if eq_2::<HeapObjectSizeTag>(
            WeakArrayList::length(entries.arrow().arrow() as *const WeakArrayList),
            WeakArrayList::capacity(entries.arrow().arrow() as *const WeakArrayList),
        ) {
            // We'd have to grow - try to compact first.
            Self::iterate_and_compact::<InsertWeakCodeClosure>(
                entries.arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
                &InsertWeakCodeClosure { _empty: 0 },
            );
        }
        // As the Code object lives outside of the sandbox in trusted space, we need
        // to use its in-sandbox wrapper object here.
        let code_slot = MaybeObjectDirectHandle::with_object_tagged_code_wrapper(
            make_weak::<CodeWrapper>(Code::wrapper(code.arrow().arrow().arrow())),
            isolate,
        );
        entries =
            cast::<Handle<WeakArrayList>, Handle<Self>, Self, WeakArrayList>(WeakArrayList::add_to_end_with_value2(
                isolate,
                Handle::<WeakArrayList>::from_handle::<Self>(entries),
                code_slot,
                Smi::from_int(groups.to_u32() as i32),
            ));
        DirectHandle::from_handle(entries)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertWeakCodeClosure {
    pub _empty: u8,
}

impl InsertWeakCodeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Tagged<Code>, p2: FlagsFooEnum) -> bool { false }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, p1: Tagged<Code>, p2: FlagsFooEnum) -> bool;
}

impl Call for InsertWeakCodeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: Tagged<Code>, p2: FlagsFooEnum) -> bool {
        InsertWeakCodeClosure::call(this, p1, p2)
    }
}

impl DependentCode {
    pub unsafe fn mark_code_for_deoptimization(
        this: *mut Self,
        mut isolate: *mut Isolate,
        mut deopt_groups: FlagsFooEnum,
    ) -> bool {
        let mut marked_something = false;
        Self::iterate_and_compact::<MarkCodeForDeoptimizationClosure>(
            this,
            IsolateForSandbox::new::<Isolate>(isolate),
            &MarkCodeForDeoptimizationClosure {
                deopt_groups: &raw mut deopt_groups,
                isolate: &raw mut isolate,
                marked_something: &raw mut marked_something,
            },
        );
        marked_something
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkCodeForDeoptimizationClosure {
    pub deopt_groups: *mut FlagsFooEnum,
    pub isolate: *mut *mut Isolate,
    pub marked_something: *mut bool,
}

impl MarkCodeForDeoptimizationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, code: Tagged<Code>, groups: FlagsFooEnum) -> bool {
        if bitand_3::<DependencyGroup>(groups, *(*this).deopt_groups).to_u32() == 0 {
            return false;
        }
        if !Code::marked_for_deoptimization(code.arrow()) {
            // Pick a single group out of the applicable deopt groups, to use as the
            // deopt reason. Only one group is reported to avoid string concatenation.
            let first_group = 1i32.wrapping_shl(count_trailing_zeros32(
                bitand_3::<DependencyGroup>(groups, *(*this).deopt_groups).to_u32(),
            )) as DependencyGroup;
            Code::set_marked_for_deoptimization_isolate(
                code.arrow(),
                *(*this).isolate,
                DependentCode::dependency_group_to_lazy_deopt_reason(first_group),
            );
            *(*this).marked_something = true;
        }
        true
    }
}

impl Call for MarkCodeForDeoptimizationClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, code: Tagged<Code>, groups: FlagsFooEnum) -> bool {
        MarkCodeForDeoptimizationClosure::call(this, code, groups)
    }
}

impl DependentCode {
    /// Fills the given entry with the last non-cleared entry in this list, and
    /// returns the new length after the last non-cleared entry has been moved.
    pub unsafe fn fill_entry_from_back(this: *mut Self, index: i32, length: i32) -> i32 {
        let mut i = length.wrapping_sub(Self::SLOTS_PER_ENTRY);
        while i > index {
            'next: {
                let obj = WeakArrayList::get(this as *const WeakArrayList, (i + Self::CODE_SLOT_OFFSET) as u32);
                if obj.base.is_cleared() {
                    break 'next;
                }
                WeakArrayList::set_maybe_object(
                    this as *mut WeakArrayList,
                    (index + Self::CODE_SLOT_OFFSET) as u32,
                    obj,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                WeakArrayList::set(
                    this as *mut WeakArrayList,
                    (index + Self::GROUPS_SLOT_OFFSET) as u32,
                    cast::<TaggedMaybeObject, TaggedSmi, Smi, UnionHeapObject>(WeakArrayList::get(
                        this as *const WeakArrayList,
                        i.wrapping_add(Self::GROUPS_SLOT_OFFSET) as u32,
                    )),
                );
                return i;
            }
            i = i.wrapping_sub(Self::SLOTS_PER_ENTRY);
        }
        // No non-cleared entry found.
        index
    }

    pub unsafe fn deoptimize_dependency_groups(this: *mut Self, isolate: *mut Isolate, groups: FlagsFooEnum) {
        let marked_something = Self::mark_code_for_deoptimization(this, isolate, groups);
        if marked_something {
            Deoptimizer::deoptimize_marked_code(isolate);
        }
    }

    pub unsafe fn empty_dependent_code(roots: *const ReadOnlyRoots) -> Tagged<Self> {
        cast::<TaggedWeakArrayListReadOnly, Tagged<Self>, Self, ReadOnly<WeakArrayList>>(
            (*roots).empty_weak_array_list(),
        )
    }

    pub unsafe fn dependency_group_name(group: DependencyGroup) -> *const i8 {
        match group {
            Self::TRANSITION_GROUP => return c"transition".as_ptr(),
            Self::PROTOTYPE_CHECK_GROUP => return c"prototype-check".as_ptr(),
            Self::PROPERTY_CELL_CHANGED_GROUP => return c"property-cell-changed".as_ptr(),
            Self::FIELD_CONST_GROUP => return c"field-const".as_ptr(),
            Self::FIELD_TYPE_GROUP => return c"field-type".as_ptr(),
            Self::FIELD_REPRESENTATION_GROUP => return c"field-representation".as_ptr(),
            Self::INITIAL_MAP_CHANGED_GROUP => return c"initial-map-changed".as_ptr(),
            Self::ALLOCATION_SITE_TRANSITION_CHANGED_GROUP => return c"allocation-site-transition-changed".as_ptr(),
            Self::CONTEXT_CELL_CHANGED_GROUP => return c"script-context-slot-property-changed".as_ptr(),
            Self::EMPTY_CONTEXT_EXTENSION_GROUP => return c"empty-context-extension".as_ptr(),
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
