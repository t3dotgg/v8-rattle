// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/dependent-code-inl.h, src/objects/dependent-code.cc, src/objects/dependent-code.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_ref_T_570_3bde1, op_shl_StdoutStream_1480, op_shl_i8_array_ref, op_shl_i8_ptr_ref,
};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bits::CountTrailingZeros32;
use crate::src::base::flags::{Flags, base_op_and_T_T_4be21};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::copies::base::bits::CountTrailingZeros_u32_32;
use crate::src::deoptimizer::deoptimize_reason::{LazyDeoptimizeReason, lazy_deoptimize_reason};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_c6a5f,
    internal_Cast_T_SourceLocation_520_ccf65, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::ContextCell;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::heap_object::{
    IsAllocationSite_Tagged_HeapObject, IsContextCell_Tagged_HeapObject, IsMap_Tagged_HeapObject,
    IsPropertyCell_Tagged_HeapObject, IsScopeInfo_Tagged_HeapObject,
};
use crate::src::objects::map::Map;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{MakeWeak, Tagged_HeapObject, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union_Map_PropertyCell_1f90};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, root_index};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::StdoutStream;

impl DependentCode {
    pub unsafe fn DeoptimizeDependencyGroups_AllocationSite(
        isolate: *mut Isolate,
        object: internal_Tagged_c3d49<AllocationSite, Tagged_HeapObject>,
        groups: Flags<u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        Self::DeoptimizeDependencyGroups(AllocationSite::dependent_code(object.op_arrow()).op_arrow(), isolate, groups);
    }

    pub unsafe fn DeoptimizeDependencyGroups_ContextCell(
        isolate: *mut Isolate,
        object: internal_Tagged_c3d49<ContextCell, Tagged_HeapObject>,
        groups: Flags<u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        Self::DeoptimizeDependencyGroups(ContextCell::dependent_code(object.op_arrow()).op_arrow(), isolate, groups);
    }

    pub unsafe fn DeoptimizeDependencyGroups_Map(
        isolate: *mut Isolate,
        object: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        groups: Flags<u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        Self::DeoptimizeDependencyGroups(Map::dependent_code(object.op_arrow()).op_arrow(), isolate, groups);
    }

    pub unsafe fn DeoptimizeDependencyGroups_PropertyCell(
        isolate: *mut Isolate,
        object: internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject>,
        groups: Flags<u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        Self::DeoptimizeDependencyGroups(PropertyCell::dependent_code(object.op_arrow()).op_arrow(), isolate, groups);
    }

    pub unsafe fn DeoptimizeDependencyGroups_ScopeInfo(
        isolate: *mut Isolate,
        object: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
        groups: Flags<u32, u32>,
    ) {
        // Shared objects are designed to never invalidate code.
        Self::DeoptimizeDependencyGroups(ScopeInfo::dependent_code(object.op_arrow()).op_arrow(), isolate, groups);
    }

    /// Get/Set {object}'s {DependentCode}.
    pub unsafe fn GetDependentCode(
        object: internal_Tagged_351e1<Union_Map_PropertyCell_1f90, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        if IsMap_Tagged_HeapObject(object.base) {
            return Map::dependent_code(
                internal_Cast_T_SourceLocation_520_31341::<Union_Map_PropertyCell_1f90, Map>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        } else if IsPropertyCell_Tagged_HeapObject(object.base) {
            return PropertyCell::dependent_code(
                internal_Cast_T_SourceLocation_520_31341::<Union_Map_PropertyCell_1f90, PropertyCell>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        } else if IsAllocationSite_Tagged_HeapObject(object.base) {
            return AllocationSite::dependent_code(
                internal_Cast_T_SourceLocation_520_31341::<Union_Map_PropertyCell_1f90, AllocationSite>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        } else if IsContextCell_Tagged_HeapObject(object.base) {
            return ContextCell::dependent_code(
                internal_Cast_T_SourceLocation_520_31341::<Union_Map_PropertyCell_1f90, ContextCell>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        } else if IsScopeInfo_Tagged_HeapObject(object.base) {
            return ScopeInfo::dependent_code(
                internal_Cast_T_SourceLocation_520_31341::<Union_Map_PropertyCell_1f90, ScopeInfo>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SetDependentCode(object: DirectHandle<Union_Map_PropertyCell_1f90>, dep: DirectHandle<Self>) {
        if IsMap_Tagged_HeapObject(object.internal_op_deref_const_5a375().base) {
            Map::set_dependent_code(
                internal_Cast_T_SourceLocation_520_cef79::<Union_Map_PropertyCell_1f90, Map>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                dep.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        } else if IsPropertyCell_Tagged_HeapObject(object.internal_op_deref_const_5a375().base) {
            PropertyCell::set_dependent_code(
                internal_Cast_T_SourceLocation_520_cef79::<Union_Map_PropertyCell_1f90, PropertyCell>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                dep.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        } else if IsAllocationSite_Tagged_HeapObject(object.internal_op_deref_const_5a375().base) {
            AllocationSite::set_dependent_code(
                internal_Cast_T_SourceLocation_520_cef79::<Union_Map_PropertyCell_1f90, AllocationSite>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                dep.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        } else if IsContextCell_Tagged_HeapObject(object.internal_op_deref_const_5a375().base) {
            ContextCell::set_dependent_code(
                internal_Cast_T_SourceLocation_520_cef79::<Union_Map_PropertyCell_1f90, ContextCell>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                dep.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        } else if IsScopeInfo_Tagged_HeapObject(object.internal_op_deref_const_5a375().base) {
            ScopeInfo::set_dependent_code(
                internal_Cast_T_SourceLocation_520_cef79::<Union_Map_PropertyCell_1f90, ScopeInfo>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                dep.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

pub unsafe fn PrintDependencyGroups(mut groups: Flags<u32, u32>) {
    while groups.to_u32() != 0 {
        let group = 1i32.wrapping_shl(CountTrailingZeros_u32_32(groups.to_u32())) as DependentCode_DependencyGroup;
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            op_shl_i8_ptr_ref::<StdoutStream>(t_1.live(), DependentCode::DependencyGroupName(group));
        }
        Flags::<u32, u32>::base_op_and_assign_T_6de1b(&raw mut groups, op_not(group));
        if groups.to_u32() != 0 {
            {
                rt::temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                op_shl_i8_array_ref::<StdoutStream, 2>(t_2.live(), c",".as_ptr() as *const [i8; 2]);
            }
        }
    }
}

impl DependentCode {
    pub unsafe fn InstallDependency(
        isolate: *mut Isolate,
        code: Handle<Code>,
        object: Handle<Union_Map_PropertyCell_1f90>,
        groups: Flags<u32, u32>,
    ) {
        if (*v8_flags.p()).trace_compilation_dependencies.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_i8_array_ref::<StdoutStream, 14>(
                    op_shl_StdoutStream_1480(
                        op_shl_i8_array_ref::<StdoutStream, 7>(
                            __Cr_op_shl_StdoutStream_ref_T_570_3bde1::<Code>(
                                op_shl_i8_array_ref::<StdoutStream, 27>(
                                    t_1.live(),
                                    c"Installing dependency of [".as_ptr() as *const [i8; 27],
                                ),
                                code,
                            ),
                            c"] on [".as_ptr() as *const [i8; 7],
                        ),
                        object,
                    ),
                    c"] in groups [".as_ptr() as *const [i8; 14],
                );
            }
            PrintDependencyGroups(groups);
            {
                rt::temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                op_shl_i8_array_ref::<StdoutStream, 3>(t_2.live(), c"]\n".as_ptr() as *const [i8; 3]);
            }
        }
        let old_deps = Handle::<Self>::internal_new_T_Isolate_ptr_8d6f3(
            Self::GetDependentCode(object.internal_op_deref_const_693fd()),
            isolate,
        );
        let new_deps =
            Self::InsertWeakCode(isolate, old_deps, groups, DirectHandle::<Code>::internal_new_T_674_f08ef(code));
        // Update the list head if necessary.
        if !new_deps.is_identical_to::<Self>(old_deps) {
            Self::SetDependentCode(
                DirectHandle::<Union_Map_PropertyCell_1f90>::internal_new_T_674_f08ef(object),
                new_deps,
            );
        }
    }

    pub unsafe fn InsertWeakCode(
        isolate: *mut Isolate,
        mut entries: Handle<Self>,
        groups: Flags<u32, u32>,
        code: DirectHandle<Code>,
    ) -> DirectHandle<Self> {
        if base_op_eq_T_T_53011::<HeapObjectSizeTag>(
            WeakArrayList::length(entries.internal_op_arrow_const_e867b().op_arrow() as *const WeakArrayList),
            WeakArrayList::capacity(entries.internal_op_arrow_const_e867b().op_arrow() as *const WeakArrayList),
        ) {
            // We'd have to grow - try to compact first.
            Self::internal_IterateAndCompact_Lambda_IsolateForSandbox_Lambda_ref_103_494b7(
                entries.internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
                &DependentCode_InsertWeakCode_Lambda { _empty: 0 },
            );
        }
        // As the Code object lives outside of the sandbox in trusted space, we need
        // to use its in-sandbox wrapper object here.
        let code_slot = MaybeObjectDirectHandle::new_Weak_CodeWrapper(
            MakeWeak::<CodeWrapper>(Code::wrapper(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())),
            isolate,
        );
        entries = internal_Cast_T_SourceLocation_520_d4b93::<WeakArrayList, Self>(
            WeakArrayList::AddToEnd_Tagged_Smi(
                isolate,
                Handle::<WeakArrayList>::new_T_172::<Self>(entries),
                code_slot,
                Smi::FromInt(groups.to_u32() as i32),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        DirectHandle::<Self>::internal_new_T_674_f08ef(entries)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DependentCode_InsertWeakCode_Lambda {
    pub _empty: u8,
}

impl DependentCode_InsertWeakCode_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        p2: Flags<u32, u32>,
    ) -> bool {
        false
    }
}

impl DependentCode {
    /// The callback is called for all non-cleared entries, and should return true
    /// iff the current entry should be cleared. The Function template argument
    /// must be of type: bool (Tagged<Code>, DependencyGroups).
    pub unsafe fn internal_IterateAndCompact_Lambda_IsolateForSandbox_Lambda_ref_103_db0d9(
        this: *mut Self,
        isolate: IsolateForSandbox,
        fn_: *const DependentCode_MarkCodeForDeoptimization_Lambda,
    ) {
        let mut len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            this as *const WeakArrayList,
        ));
        if len == 0 {
            return;
        }
        // We compact during traversal, thus use a somewhat custom loop construct:
        //
        // - Loop back-to-front s.t. trailing cleared entries can simply drop off
        //   the back of the list.
        // - Any cleared slots are filled from the back of the list.
        // TODO(375937549): Convert to uint32_t.
        let mut i = (len as i32).wrapping_sub(Self::kSlotsPerEntry);
        while i >= 0 {
            let obj = WeakArrayList::Get(this as *const WeakArrayList, i.wrapping_add(Self::kCodeSlotOffset) as u32);
            if obj.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                len = Self::FillEntryFromBack(this, i, len as i32) as u32;
                i = i.wrapping_sub(Self::kSlotsPerEntry);
                continue;
            }
            if DependentCode_MarkCodeForDeoptimization_Lambda::call(
                fn_,
                CodeWrapper::code(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<CodeWrapper>(
                        obj.base.GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    isolate,
                ),
                Flags::<u32, u32>::base_new_T_8f479(
                    WeakArrayList::Get(this as *const WeakArrayList, i.wrapping_add(Self::kGroupsSlotOffset) as u32)
                        .base
                        .ToSmi()
                        .value() as u32,
                ),
            ) {
                len = Self::FillEntryFromBack(this, i, len as i32) as u32;
            }
            i = i.wrapping_sub(Self::kSlotsPerEntry);
        }
        WeakArrayList::set_length(this as *mut WeakArrayList, len);
    }

    pub unsafe fn internal_IterateAndCompact_Lambda_IsolateForSandbox_Lambda_ref_103_494b7(
        this: *mut Self,
        isolate: IsolateForSandbox,
        fn_: *const DependentCode_InsertWeakCode_Lambda,
    ) {
        let mut len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(
            this as *const WeakArrayList,
        ));
        if len == 0 {
            return;
        }
        // We compact during traversal, thus use a somewhat custom loop construct:
        //
        // - Loop back-to-front s.t. trailing cleared entries can simply drop off
        //   the back of the list.
        // - Any cleared slots are filled from the back of the list.
        // TODO(375937549): Convert to uint32_t.
        let mut i = (len as i32).wrapping_sub(Self::kSlotsPerEntry);
        while i >= 0 {
            let obj = WeakArrayList::Get(this as *const WeakArrayList, i.wrapping_add(Self::kCodeSlotOffset) as u32);
            if obj.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                len = Self::FillEntryFromBack(this, i, len as i32) as u32;
                i = i.wrapping_sub(Self::kSlotsPerEntry);
                continue;
            }
            if DependentCode_InsertWeakCode_Lambda::call(
                fn_,
                CodeWrapper::code(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<CodeWrapper>(
                        obj.base.GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    isolate,
                ),
                Flags::<u32, u32>::base_new_T_8f479(
                    WeakArrayList::Get(this as *const WeakArrayList, i.wrapping_add(Self::kGroupsSlotOffset) as u32)
                        .base
                        .ToSmi()
                        .value() as u32,
                ),
            ) {
                len = Self::FillEntryFromBack(this, i, len as i32) as u32;
            }
            i = i.wrapping_sub(Self::kSlotsPerEntry);
        }
        WeakArrayList::set_length(this as *mut WeakArrayList, len);
    }

    pub unsafe fn MarkCodeForDeoptimization(
        this: *mut Self,
        mut isolate: *mut Isolate,
        mut deopt_groups: Flags<u32, u32>,
    ) -> bool {
        let mut marked_something = false;
        Self::internal_IterateAndCompact_Lambda_IsolateForSandbox_Lambda_ref_103_db0d9(
            this,
            IsolateForSandbox::new_Isolate(isolate),
            &DependentCode_MarkCodeForDeoptimization_Lambda {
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
pub struct DependentCode_MarkCodeForDeoptimization_Lambda {
    pub deopt_groups: *mut Flags<u32, u32>,
    pub isolate: *mut *mut Isolate,
    pub marked_something: *mut bool,
}

impl DependentCode_MarkCodeForDeoptimization_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        groups: Flags<u32, u32>,
    ) -> bool {
        if base_op_and_T_T_4be21(groups, *(*this).deopt_groups).to_u32() == 0 {
            return false;
        }
        if !Code::marked_for_deoptimization(code.op_arrow()) {
            // Pick a single group out of the applicable deopt groups, to use as the
            // deopt reason. Only one group is reported to avoid string concatenation.
            let first_group = 1i32
                .wrapping_shl(CountTrailingZeros32(base_op_and_T_T_4be21(groups, *(*this).deopt_groups).to_u32()))
                as DependentCode_DependencyGroup;
            Code::SetMarkedForDeoptimization(
                code.op_arrow(),
                *(*this).isolate,
                DependentCode::DependencyGroupToLazyDeoptReason(first_group),
            );
            *(*this).marked_something = true;
        }
        true
    }
}

impl DependentCode {
    /// Fills the given entry with the last non-cleared entry in this list, and
    /// returns the new length after the last non-cleared entry has been moved.
    pub unsafe fn FillEntryFromBack(this: *mut Self, index: i32, length: i32) -> i32 {
        let mut i = length.wrapping_sub(Self::kSlotsPerEntry);
        while i > index {
            'next: {
                let obj =
                    WeakArrayList::Get(this as *const WeakArrayList, i.wrapping_add(Self::kCodeSlotOffset) as u32);
                if obj.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                    break 'next;
                }
                WeakArrayList::Set_Tagged_MaybeObject(
                    this as *mut WeakArrayList,
                    index.wrapping_add(Self::kCodeSlotOffset) as u32,
                    obj,
                    UPDATE_WRITE_BARRIER,
                );
                WeakArrayList::Set(
                    this as *mut WeakArrayList,
                    index.wrapping_add(Self::kGroupsSlotOffset) as u32,
                    internal_Cast_T_SourceLocation_520_c6a5f::<MaybeObject>(
                        WeakArrayList::Get(
                            this as *const WeakArrayList,
                            i.wrapping_add(Self::kGroupsSlotOffset) as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                return i;
            }
            i = i.wrapping_sub(Self::kSlotsPerEntry);
        }
        // No non-cleared entry found.
        index
    }

    pub unsafe fn DeoptimizeDependencyGroups(this: *mut Self, isolate: *mut Isolate, groups: Flags<u32, u32>) {
        let marked_something = Self::MarkCodeForDeoptimization(this, isolate, groups);
        if marked_something {
            Deoptimizer::DeoptimizeMarkedCode(isolate);
        }
    }

    pub unsafe fn empty_dependent_code(roots: *const ReadOnlyRoots) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_ccf65::<WeakArrayList, Self>(
            (*roots).empty_weak_array_list(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn DependencyGroupName(group: DependentCode_DependencyGroup) -> *const i8 {
        match group {
            Self::kTransitionGroup => return c"transition".as_ptr(),
            Self::kPrototypeCheckGroup => return c"prototype-check".as_ptr(),
            Self::kPropertyCellChangedGroup => return c"property-cell-changed".as_ptr(),
            Self::kFieldConstGroup => return c"field-const".as_ptr(),
            Self::kFieldTypeGroup => return c"field-type".as_ptr(),
            Self::kFieldRepresentationGroup => return c"field-representation".as_ptr(),
            Self::kInitialMapChangedGroup => return c"initial-map-changed".as_ptr(),
            Self::kAllocationSiteTransitionChangedGroup => return c"allocation-site-transition-changed".as_ptr(),
            Self::kContextCellChangedGroup => return c"script-context-slot-property-changed".as_ptr(),
            Self::kEmptyContextExtensionGroup => return c"empty-context-extension".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn DependencyGroupToLazyDeoptReason(group: DependentCode_DependencyGroup) -> LazyDeoptimizeReason {
        match group {
            Self::kTransitionGroup => return lazy_deoptimize_reason::kMapDeprecated,
            Self::kPrototypeCheckGroup => return lazy_deoptimize_reason::kPrototypeChange,
            Self::kPropertyCellChangedGroup => return lazy_deoptimize_reason::kPropertyCellChange,
            Self::kFieldConstGroup => return lazy_deoptimize_reason::kFieldTypeConstChange,
            Self::kFieldTypeGroup => return lazy_deoptimize_reason::kFieldTypeChange,
            Self::kFieldRepresentationGroup => return lazy_deoptimize_reason::kFieldRepresentationChange,
            Self::kInitialMapChangedGroup => return lazy_deoptimize_reason::kInitialMapChange,
            Self::kAllocationSiteTransitionChangedGroup => {
                return lazy_deoptimize_reason::kAllocationSiteTransitionChange;
            }
            Self::kContextCellChangedGroup => return lazy_deoptimize_reason::kContextCellChange,
            Self::kEmptyContextExtensionGroup => return lazy_deoptimize_reason::kEmptyContextExtensionChange,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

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

pub type DependentCode_DependencyGroup = u32;
impl DependentCode {
    /// Group of code objects that embed a transition to this map, and depend on
    /// being deoptimized when the transition is replaced by a new version.
    pub const kTransitionGroup: DependentCode_DependencyGroup = 1 << 0;
    /// Group of code objects that omit run-time prototype checks for prototypes
    /// described by this map. The group is deoptimized whenever the following
    /// conditions hold, possibly invalidating the assumptions embedded in the
    /// code:
    /// a) A fast-mode object described by this map changes shape (and
    /// transitions to a new map), or
    /// b) A dictionary-mode prototype described by this map changes shape, the
    /// const-ness of one of its properties changes, or its [[Prototype]]
    /// changes (only the latter causes a transition).
    pub const kPrototypeCheckGroup: DependentCode_DependencyGroup = 1 << 1;
    /// Group of code objects that depends on global property values in property
    /// cells not being changed.
    pub const kPropertyCellChangedGroup: DependentCode_DependencyGroup = 1 << 2;
    /// Group of code objects that omit run-time checks for field(s) introduced
    /// by this map, i.e. for the field type.
    pub const kFieldTypeGroup: DependentCode_DependencyGroup = 1 << 3;
    pub const kFieldConstGroup: DependentCode_DependencyGroup = 1 << 4;
    pub const kFieldRepresentationGroup: DependentCode_DependencyGroup = 1 << 5;
    /// Group of code objects that omit run-time type checks for initial maps of
    /// constructors.
    pub const kInitialMapChangedGroup: DependentCode_DependencyGroup = 1 << 6;
    /// Group of code objects that depend on element transition information in
    /// AllocationSites not being changed.
    pub const kAllocationSiteTransitionChangedGroup: DependentCode_DependencyGroup = 1 << 7;
    /// Group of code objects that depend on a slot side table property of
    /// a ScriptContext not being changed.
    pub const kContextCellChangedGroup: DependentCode_DependencyGroup = 1 << 8;
    /// Group of code objects that depend on particular context's extension
    /// slot to be empty.
    pub const kEmptyContextExtensionGroup: DependentCode_DependencyGroup = 1 << 9;

    pub const kEmptyDependentCode: RootIndex = root_index::kEmptyWeakArrayList;

    /// Constants exposed for tests.
    /// {code: weak InstructionStream, groups: Smi}.
    pub const kSlotsPerEntry: i32 = 2;

    pub const kCodeSlotOffset: i32 = 0;

    pub const kGroupsSlotOffset: i32 = 1;
}

#[inline]
pub unsafe fn op_not(val: DependentCode_DependencyGroup) -> Flags<u32, u32> {
    Flags::<u32, u32>::base_new_T_a7beb(val).base_op_not_const_0d4b9()
}
