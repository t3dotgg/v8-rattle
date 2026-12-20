// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/module-inl.h, src/objects/module.cc, src/objects/module.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_callbacks::{ModuleImportPhase, module_import_phase};
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137, v8_Nothing_135_f3b17};
use crate::include::v8_promise::{Promise, kPromiseHandlerAddedAfterReject};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_Handle_String__ptr_Lambda;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_SuppressDebug_0};
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_set::{unordered_set_2a12, unordered_set_Handle_Module_a8af};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{BitField_bool_0_1, BitField_u32_1_30, base_kShift_41d33};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kTaggedSize, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::debug::debug::{Debug, SuppressDebug};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_InState_Module_0, DirectHandle_InState_Module_2, DirectHandle_InState_Module_4,
    DirectHandle_InState_Module_5, DirectHandle_InState_Module_6, DirectHandle_InState_Module_7,
    DirectHandle_InState_SourceTextModule_1, DirectHandle_InState_SourceTextModule_2,
    DirectHandle_InState_SourceTextModule_4, DirectHandle_InState_SourceTextModule_5,
    DirectHandle_InState_SourceTextModule_6, DirectHandle_InState_SourceTextModule_7,
    DirectHandle_InState_SyntheticModule_1, DirectHandle_InState_SyntheticModule_3, Handle, Handle_InState_Module_0,
    Handle_InState_Module_1, Handle_InState_Module_3, Handle_InState_SourceTextModule_1,
    Handle_InState_SourceTextModule_2, Handle_InState_SourceTextModule_3, Handle_InState_SourceTextModule_7,
    UncheckedCast, UncheckedCast_128, direct_handle_Object, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    Cast_569, CheckedCast_888e, CheckedCast_Handle_SourceTextModule, CheckedCast_SourceTextModule_518b,
    Is_SourceTextModule, Is_SyntheticModule_Module, TryCast_Module_Object_Handle, TryCast_SourceTextModule_61f1,
    TryCast_SourceTextModule_Module_Handle, TryCast_SourceTextModule_Module_Tagged, TryCast_cbd9,
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Is_T_202_4531b, internal_TryCast_T_T_281_93b7f,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase, TaggedArrayBase_ArrayList_Object_HeapObject,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    HashTable, HashTableBase, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape, kElementsStartIndex,
    kEntrySize,
};
use crate::src::objects::heap_object::{
    HeapObject, IsJSDeferredModuleNamespace_Tagged_HeapObject, IsJSModuleNamespace, IsJSPromise_Tagged_HeapObject,
    IsJSReceiver, IsSourceTextModule, IsSourceTextModule_Tagged_HeapObject, IsSymbol, IsSymbol_Tagged_HeapObject,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_objects::{JSObject, JSReceiver, JSSpecialObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CLEAR_INOBJECT_PROPERTIES, GetShouldThrow, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode, comparison_result,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    IsTdzHole, IsTheHole, IsTheHole_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ABSENT, DONT_DELETE, PropertyAttributes, PropertyDetails, property_cell_type, property_kind,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{
    ModuleRequest, Module_ResolveSet, SourceTextModule, SourceTextModuleInfo,
    SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121,
    SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128,
    SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1163,
    SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168,
    SourceTextModule_AsyncModuleExecutionRejected_Lambda_1210,
    SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216, SourceTextModule_Evaluate_Lambda_1088,
    SourceTextModule_Evaluate_Lambda_1092, SourceTextModule_FinishInstantiate_Lambda_737,
    SourceTextModule_FinishInstantiate_Lambda_742, SourceTextModule_GatherAvailableAncestors_Lambda_909,
    SourceTextModule_GatherAvailableAncestors_Lambda_910, SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda,
    SourceTextModule_InnerModuleEvaluation_Lambda_1393, SourceTextModule_InnerModuleEvaluation_Lambda_1399,
    SourceTextModule_InnerModuleEvaluation_Lambda_1404, SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498,
    SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516,
    SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531,
    SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544,
    SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548,
    SourceTextModule_IsModuleSCCEvaluated_Lambda_1609, SourceTextModule_IsModuleSCCEvaluated_Lambda_1610,
    SourceTextModule_IsModuleSCCEvaluated_Lambda_1615, SourceTextModule_ReadyForSyncExecution_Lambda_1677,
    SourceTextModule_ReadyForSyncExecution_Lambda_1681, SourceTextModule_ReadyForSyncExecution_Lambda_1693,
    SourceTextModule_ReadyForSyncExecution_Lambda_1696,
};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::Struct;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    Tagged_0862, Tagged_Object, Tagged_Union_Cell_Undefined, Tagged_Union_JSPromise_Undefined, internal_Tagged_351e1,
    internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember, TaggedMember_Union_Cell_Undefined, TaggedMember_Union_JSPromise_Undefined,
};
use crate::src::objects::union::{JSAny, Union_1fd9, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::{ZoneForwardList, ZoneUnorderedSet_Tagged_SourceTextModule_Hash, ZoneVector};
use rt::offset_of;

impl ScriptOrModule {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn resource_name(this: *const Self) -> Tagged_Object {
        (*this).resource_name_.internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn host_defined_options(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        (*this).host_defined_options_.internal_load_const_2c95f()
    }
}

impl SourceTextModule {
    /// Whether or not this module contains a toplevel await. Set during module
    /// creation and does not change afterwards.
    #[inline]
    pub unsafe fn has_toplevel_await(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn set_has_toplevel_await(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.internal_with_BitField_bool_0_1_bool_const_70_3d21e(value));
    }

    #[inline]
    pub unsafe fn async_evaluation_ordinal(this: *const Self) -> u32 {
        Self::flags(this)
            .base
            .internal_get_const_64_3de9d::<1, 30, { BitField_u32_1_30::base_kMask_b2043 }, { base_kShift_41d33 }>()
    }

    #[inline]
    pub unsafe fn set_async_evaluation_ordinal(this: *mut Self, value: u32) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_u32_1_30(value));
    }
}

impl ModuleRequest {
    #[inline]
    pub unsafe fn position(this: *const Self) -> u32 { Self::flags(this).position() }

    #[inline]
    pub unsafe fn phase(this: *const Self) -> ModuleImportPhase {
        let value = Self::flags(this).phase();
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Hash {
    pub _empty: u8,
}

impl Module_Hash {
    #[inline(always)]
    pub unsafe fn call(self, module: internal_Tagged_c3d49<Module>) -> usize {
        Module::hash(module.op_arrow()) as usize
    }
}

impl SourceTextModule {
    /// Get the SourceTextModuleInfo associated with the code.
    #[inline]
    pub unsafe fn info(this: *const Self) -> internal_Tagged_c3d49<SourceTextModuleInfo> {
        ScopeInfo::ModuleDescriptorInfo(
            SharedFunctionInfo::scope_info(Self::GetSharedFunctionInfo(this).op_arrow()).op_arrow(),
        )
    }
}

impl SourceTextModuleInfo {
    #[inline]
    pub unsafe fn module_requests(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                Self::kModuleRequestsIndex,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn special_exports(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                Self::kSpecialExportsIndex,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regular_exports(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                Self::kRegularExportsIndex,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regular_imports(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                Self::kRegularImportsIndex,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn namespace_imports(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                Self::kNamespaceImportsIndex,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// TODO(crbug.com/401059828): make it DEBUG only, once investigation is over.
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: internal_Tagged_c3d49<Self>) -> bool {
        Self::regular_exports(this).base.base.op_eq::<1>(Self::regular_exports(other.op_arrow()).base.base)
            && Self::regular_imports(this).base.base.op_eq::<1>(Self::regular_imports(other.op_arrow()).base.base)
            && Self::special_exports(this).base.base.op_eq::<1>(Self::special_exports(other.op_arrow()).base.base)
            && Self::namespace_imports(this).base.base.op_eq::<1>(Self::namespace_imports(other.op_arrow()).base.base)
            && Self::module_requests(this).base.base.op_eq::<1>(Self::module_requests(other.op_arrow()).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleHandleHash {
    pub _empty: u8,
}

impl ModuleHandleHash {
    #[inline(always)]
    pub unsafe fn call(self, module: DirectHandle<Module>) -> usize {
        Module::hash(module.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleHandleEqual {
    pub _empty: u8,
}

impl ModuleHandleEqual {
    #[inline(always)]
    pub unsafe fn call(self, lhs: DirectHandle<Module>, rhs: DirectHandle<Module>) -> bool {
        lhs.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(rhs.internal_op_deref_const_6bcd5().base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedModuleSet {
    pub base: unordered_set_Handle_Module_a8af,
}

impl rt::Destroy for UnorderedModuleSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedModuleSet) { UnorderedModuleSet::dtor(this) }
}

impl UnorderedModuleSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_Handle_Module_a8af::__Cr_dtor_6ff7b(this as *mut unordered_set_Handle_Module_a8af);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        unordered_set_Handle_Module_a8af::ctor_usize_T_T_T(
            this as *mut unordered_set_Handle_Module_a8af,
            2,
            &rt::zeroed!(ModuleHandleHash),
            &rt::zeroed!(ModuleHandleEqual),
            &ZoneAllocator::<Handle<Module>>::new(zone),
        );
    }
}

impl Module {
    /// Dispatches [module] to the handler in [handlers...] whose
    /// Handle/DirectHandle<InState<ModuleT, kStates...>> parameter matches
    /// module->status(). Any status not handled by [handlers...] (including
    /// out-of-range values from heap corruption) crashes reliably, naming the
    /// actual and expected statuses in all build modes.
    #[inline]
    pub unsafe fn MatchState_DirectHandle_de1a(
        module: DirectHandle<SourceTextModule>,
        handlers: *mut SourceTextModule_AsyncModuleExecutionRejected_Lambda_1210,
        handlers_3: *mut SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216,
    ) {
        let kHandledMask: u32 = 160;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_07b02 = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_07b02);
            *(v_1 as *mut SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216::call(
                    &raw mut overloaded as *const SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216,
                    UncheckedCast_128::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 5>>(module),
                );
                return;
            }
            Self::kEvaluated => {}
            Self::kEvaluatedError => return,
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_DirectHandle_45eb(
        module: DirectHandle<SourceTextModule>,
        handlers: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531,
        handlers_3: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544,
        handlers_4: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548,
    ) -> bool {
        let kHandledMask: u32 = 224;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_Lambda_3653e = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_Lambda_3653e);
            *(v_1 as *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531) = *handlers;
            *((v_1 as *mut u8).add(offset_of!(internal_Module_Overloaded_Lambda_Lambda_Lambda_3653e, isolate_bytes_))
                as *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548) = *handlers_4;
            *v_1
        };
        let status = Self::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531::call(
                    &raw mut overloaded
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531,
                    UncheckedCast_128::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 5>>(module),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544::call(
                    &raw mut overloaded
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544,
                    UncheckedCast_128::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 6>>(module),
                );
            }
            Self::kEvaluatedError => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(internal_Module_Overloaded_Lambda_Lambda_Lambda_3653e, isolate_bytes_))
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548,
                    UncheckedCast_128::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 7>>(module),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_DirectHandle_85e5(
        module: DirectHandle<SourceTextModule>,
        handlers: *mut SourceTextModule_IsModuleSCCEvaluated_Lambda_1609,
        handlers_3: *mut SourceTextModule_IsModuleSCCEvaluated_Lambda_1610,
        handlers_4: *mut SourceTextModule_IsModuleSCCEvaluated_Lambda_1615,
    ) -> bool {
        let kHandledMask: u32 = 248;
        let mut overloaded = internal_Module_Overloaded_Lambda_Lambda_Lambda_d9363 { _empty: 0 };
        let status = Self::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return SourceTextModule_IsModuleSCCEvaluated_Lambda_1609::call(
                    &raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1609,
                    DirectHandle::<Module_InState_SourceTextModule_3_4>::new_T_669::<
                        internal_Module_InState_25c13<SourceTextModule, 3>,
                    >(UncheckedCast_128::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 3>,
                    >(module)),
                );
            }
            Self::kEvaluating => {
                return SourceTextModule_IsModuleSCCEvaluated_Lambda_1609::call(
                    &raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1609,
                    DirectHandle::<Module_InState_SourceTextModule_3_4>::new_T_669::<
                        internal_Module_InState_25c13<SourceTextModule, 4>,
                    >(UncheckedCast_128::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 4>,
                    >(module)),
                );
            }
            Self::kEvaluatingAsync => {
                return SourceTextModule_IsModuleSCCEvaluated_Lambda_1610::call(
                    &raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1610,
                    DirectHandle::<Module_InState_SourceTextModule_5_6>::new_T_669::<
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(UncheckedCast_128::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(module)),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_IsModuleSCCEvaluated_Lambda_1610::call(
                    &raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1610,
                    DirectHandle::<Module_InState_SourceTextModule_5_6>::new_T_669::<
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(UncheckedCast_128::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(module)),
                );
            }
            Self::kEvaluatedError => {
                return SourceTextModule_IsModuleSCCEvaluated_Lambda_1615::call(
                    &raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1615,
                    UncheckedCast_128::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 7>>(module),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_DirectHandle_e53f(
        module: DirectHandle<SourceTextModule>,
        handlers: *mut SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda,
    ) {
        let kHandledMask: u32 = 32;
        let mut overloaded: Module_Overloaded_Lambda = {
            rt::local!(v_1, Module_Overloaded_Lambda);
            *(v_1 as *mut SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda) = *handlers;
            *v_1
        };
        let status = Self::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda::call(
                    &raw mut overloaded as *const SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda,
                    UncheckedCast_128::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 5>>(module),
                );
                return;
            }
            Self::kEvaluated => {}
            Self::kEvaluatedError => {}
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_69f67(
        module: Handle<Self>,
        handlers: *mut Module_ResetGraph_Lambda_146,
        handlers_3: *mut Module_ResetGraph_Lambda_155,
    ) {
        let kHandledMask: u32 = 239;
        let mut overloaded: Module_Overloaded<Module_ResetGraph_Lambda_146, Module_ResetGraph_Lambda_155> = {
            rt::local!(v_1, Module_Overloaded<Module_ResetGraph_Lambda_146, Module_ResetGraph_Lambda_155>);
            *(v_1 as *mut Module_ResetGraph_Lambda_155) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow());
        match status {
            Self::kUnlinked => return,
            Self::kPreLinking => {
                Module_ResetGraph_Lambda_155::call(
                    &raw mut overloaded as *const Module_ResetGraph_Lambda_155,
                    DirectHandle::<Module_InState_Module_1_2>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 1>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 1>>(module)),
                );
                return;
            }
            Self::kLinking => {
                Module_ResetGraph_Lambda_155::call(
                    &raw mut overloaded as *const Module_ResetGraph_Lambda_155,
                    DirectHandle::<Module_InState_Module_1_2>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 2>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 2>>(module)),
                );
                return;
            }
            Self::kLinked => return,
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => return,
            Self::kEvaluated => return,
            Self::kEvaluatedError => return,
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_1bf1b(
        module: Handle<Self>,
        handlers: *mut Module_PrepareInstantiate_Lambda_270,
        handlers_3: *mut Module_PrepareInstantiate_Lambda_272,
    ) -> bool {
        let kHandledMask: u32 = 235;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_c2b52 = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_c2b52);
            *(v_1 as *mut Module_PrepareInstantiate_Lambda_272) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow());
        match status {
            Self::kUnlinked => {
                return Module_PrepareInstantiate_Lambda_272::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_272,
                    UncheckedCast::<Self, internal_Module_InState_25c13<Self, 0>>(module),
                );
            }
            Self::kPreLinking => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle::<internal_Module_InState_2d25d<1>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 1>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 1>>(module)),
                );
            }
            Self::kLinking => {}
            Self::kLinked => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle::<internal_Module_InState_2d25d<1>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 3>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 3>>(module)),
                );
            }
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle::<internal_Module_InState_2d25d<1>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 5>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 5>>(module)),
                );
            }
            Self::kEvaluated => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle::<internal_Module_InState_2d25d<1>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 6>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 6>>(module)),
                );
            }
            Self::kEvaluatedError => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle::<internal_Module_InState_2d25d<1>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 7>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 7>>(module)),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_e9db5(
        module: Handle<Self>,
        handlers: *mut Module_FinishInstantiate_Lambda_295,
        handlers_3: *mut Module_FinishInstantiate_Lambda_297,
    ) -> bool {
        let kHandledMask: u32 = 238;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_327c1 = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_327c1);
            *(v_1 as *mut Module_FinishInstantiate_Lambda_297) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow());
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {
                return Module_FinishInstantiate_Lambda_297::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_297,
                    UncheckedCast::<Self, internal_Module_InState_25c13<Self, 1>>(module),
                );
            }
            Self::kLinking => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle::<internal_Module_InState_2d25d<2>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 2>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 2>>(module)),
                );
            }
            Self::kLinked => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle::<internal_Module_InState_2d25d<2>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 3>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 3>>(module)),
                );
            }
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle::<internal_Module_InState_2d25d<2>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 5>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 5>>(module)),
                );
            }
            Self::kEvaluated => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle::<internal_Module_InState_2d25d<2>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 6>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 6>>(module)),
                );
            }
            Self::kEvaluatedError => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle::<internal_Module_InState_2d25d<2>>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 7>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 7>>(module)),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_Module_4d4c(
        module: Handle<Self>,
        handlers: *mut Module_Evaluate_Lambda_386,
        handlers_3: *mut Module_Evaluate_Lambda_396,
        handlers_4: *mut Module_Evaluate_Lambda_414,
        handlers_5: *mut Module_Evaluate_Lambda_433,
    ) -> MaybeDirectHandle<JSPromise> {
        let kHandledMask: u32 = 232;
        let mut overloaded: Module_Overloaded_Lambda_Lambda_Lambda_Lambda = {
            rt::local!(v_1, Module_Overloaded_Lambda_Lambda_Lambda_Lambda);
            *(v_1 as *mut Module_Evaluate_Lambda_386) = *handlers;
            *((v_1 as *mut u8).add(offset_of!(Module_Overloaded_Lambda_Lambda_Lambda_Lambda, isolate_bytes_))
                as *mut Module_Evaluate_Lambda_396) = *handlers_3;
            *((v_1 as *mut u8).add(offset_of!(Module_Overloaded_Lambda_Lambda_Lambda_Lambda, isolate_bytes__))
                as *mut Module_Evaluate_Lambda_414) = *handlers_4;
            *((v_1 as *mut u8).add(offset_of!(Module_Overloaded_Lambda_Lambda_Lambda_Lambda, isolate_bytes___))
                as *mut Module_Evaluate_Lambda_433) = *handlers_5;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow());
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return Module_Evaluate_Lambda_433::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(Module_Overloaded_Lambda_Lambda_Lambda_Lambda, isolate_bytes___))
                        as *const Module_Evaluate_Lambda_433,
                    UncheckedCast::<Self, internal_Module_InState_25c13<Self, 3>>(module),
                );
            }
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return Module_Evaluate_Lambda_386::call(
                    &raw mut overloaded as *const Module_Evaluate_Lambda_386,
                    DirectHandle_InState_Module_5::internal_new_T_674_f08ef(UncheckedCast::<
                        Self,
                        internal_Module_InState_25c13<Self, 5>,
                    >(module)),
                );
            }
            Self::kEvaluated => {
                return Module_Evaluate_Lambda_396::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(Module_Overloaded_Lambda_Lambda_Lambda_Lambda, isolate_bytes_))
                        as *const Module_Evaluate_Lambda_396,
                    DirectHandle_InState_Module_6::internal_new_T_674_f08ef(UncheckedCast::<
                        Self,
                        internal_Module_InState_25c13<Self, 6>,
                    >(module)),
                );
            }
            Self::kEvaluatedError => {
                return Module_Evaluate_Lambda_414::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(Module_Overloaded_Lambda_Lambda_Lambda_Lambda, isolate_bytes__))
                        as *const Module_Evaluate_Lambda_414,
                    DirectHandle_InState_Module_7::internal_new_T_674_f08ef(UncheckedCast::<
                        Self,
                        internal_Module_InState_25c13<Self, 7>,
                    >(module)),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_57b66(
        module: Handle<Self>,
        handlers: *mut SourceTextModule_ReadyForSyncExecution_Lambda_1677,
        handlers_3: *mut SourceTextModule_ReadyForSyncExecution_Lambda_1681,
    ) -> bool {
        let kHandledMask: u32 = 216;
        let mut overloaded = internal_Module_Overloaded_Lambda_Lambda_db16e { _empty: 0 };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow());
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1677::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1677,
                    DirectHandle::<Module_InState_Module_3_6_7>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 3>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 3>>(module)),
                );
            }
            Self::kEvaluating => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1681::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1681,
                    DirectHandle_InState_Module_4::internal_new_T_674_f08ef(UncheckedCast::<
                        Self,
                        internal_Module_InState_25c13<Self, 4>,
                    >(module)),
                );
            }
            Self::kEvaluatingAsync => {}
            Self::kEvaluated => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1677::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1677,
                    DirectHandle::<Module_InState_Module_3_6_7>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 6>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 6>>(module)),
                );
            }
            Self::kEvaluatedError => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1677::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1677,
                    DirectHandle::<Module_InState_Module_3_6_7>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<Self, 7>,
                    >(UncheckedCast::<Self, internal_Module_InState_25c13<Self, 7>>(module)),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_0f9e8(
        module: Handle<Self>,
        handlers: *mut SourceTextModule_FinishInstantiate_Lambda_737,
        handlers_3: *mut SourceTextModule_FinishInstantiate_Lambda_742,
    ) {
        let kHandledMask: u32 = 236;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_352fb = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_352fb);
            *(v_1 as *mut SourceTextModule_FinishInstantiate_Lambda_737) = *handlers;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow());
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {
                SourceTextModule_FinishInstantiate_Lambda_737::call(
                    &raw mut overloaded as *const SourceTextModule_FinishInstantiate_Lambda_737,
                    DirectHandle_InState_Module_2::internal_new_T_674_f08ef(UncheckedCast::<
                        Self,
                        internal_Module_InState_25c13<Self, 2>,
                    >(module)),
                );
                return;
            }
            Self::kLinked => return,
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => return,
            Self::kEvaluated => return,
            Self::kEvaluatedError => return,
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_cbe7(
        module: Handle<SourceTextModule>,
        handlers: *mut Module_Evaluate_Lambda_330,
        handlers_3: *mut Module_Evaluate_Lambda_334,
        handlers_4: *mut Module_Evaluate_Lambda_341,
    ) -> Handle<Self> {
        let kHandledMask: u32 = 232;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_Lambda_8da4e = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_Lambda_8da4e);
            *(v_1 as *mut Module_Evaluate_Lambda_334) = *handlers_3;
            *((v_1 as *mut u8).add(offset_of!(internal_Module_Overloaded_Lambda_Lambda_Lambda_8da4e, isolate_bytes_))
                as *mut Module_Evaluate_Lambda_341) = *handlers_4;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return Module_Evaluate_Lambda_330::call(
                    &raw mut overloaded as *const Module_Evaluate_Lambda_330,
                    UncheckedCast::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 3>>(module),
                );
            }
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return Module_Evaluate_Lambda_334::call(
                    &raw mut overloaded as *const Module_Evaluate_Lambda_334,
                    DirectHandle::<Module_InState_SourceTextModule_5_6>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(module)),
                );
            }
            Self::kEvaluated => {
                return Module_Evaluate_Lambda_334::call(
                    &raw mut overloaded as *const Module_Evaluate_Lambda_334,
                    DirectHandle::<Module_InState_SourceTextModule_5_6>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(module)),
                );
            }
            Self::kEvaluatedError => {
                return Module_Evaluate_Lambda_341::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(internal_Module_Overloaded_Lambda_Lambda_Lambda_8da4e, isolate_bytes_))
                        as *const Module_Evaluate_Lambda_341,
                    UncheckedCast::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 7>>(module),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_68c6(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModule_Evaluate_Lambda_1088,
        handlers_3: *mut SourceTextModule_Evaluate_Lambda_1092,
    ) -> bool {
        let kHandledMask: u32 = 96;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_121bd = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_121bd);
            *(v_1 as *mut SourceTextModule_Evaluate_Lambda_1092) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return SourceTextModule_Evaluate_Lambda_1088::call(
                    &raw mut overloaded as *const SourceTextModule_Evaluate_Lambda_1088,
                    DirectHandle_InState_SourceTextModule_5::internal_new_T_674_f08ef(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(module)),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_Evaluate_Lambda_1092::call(
                    &raw mut overloaded as *const SourceTextModule_Evaluate_Lambda_1092,
                    DirectHandle_InState_SourceTextModule_6::internal_new_T_674_f08ef(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(module)),
                );
            }
            Self::kEvaluatedError => {}
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_320e(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121,
        handlers_3: *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128,
    ) -> Maybe<bool> {
        let kHandledMask: u32 = 160;
        let mut overloaded: Module_Overloaded<
            SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121,
            SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128,
        > = {
            rt::local!(v_1, Module_Overloaded<SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121, SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128>);
            *(v_1 as *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128::call(
                    &raw mut overloaded as *const SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128,
                    UncheckedCast::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 5>>(module),
                );
            }
            Self::kEvaluated => {}
            Self::kEvaluatedError => {
                return SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121::call(
                    &raw mut overloaded as *const SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121,
                    DirectHandle_InState_SourceTextModule_7::internal_new_T_674_f08ef(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 7>,
                    >(module)),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_51fe(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1163,
        handlers_3: *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168,
    ) {
        let kHandledMask: u32 = 160;
        let mut overloaded: Module_Overloaded<
            SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1163,
            SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168,
        > = {
            rt::local!(v_1, Module_Overloaded<SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1163, SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168>);
            *(v_1 as *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168::call(
                    &raw mut overloaded
                        as *const SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168,
                    UncheckedCast::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 5>>(module),
                );
                return;
            }
            Self::kEvaluated => {}
            Self::kEvaluatedError => return,
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_3a7a(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModule_InnerModuleEvaluation_Lambda_1393,
        handlers_3: *mut SourceTextModule_InnerModuleEvaluation_Lambda_1399,
        handlers_4: *mut SourceTextModule_InnerModuleEvaluation_Lambda_1404,
    ) -> bool {
        let kHandledMask: u32 = 248;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_Lambda_80a82 = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_Lambda_80a82);
            *(v_1 as *mut SourceTextModule_InnerModuleEvaluation_Lambda_1399) = *handlers_3;
            *((v_1 as *mut u8).add(offset_of!(internal_Module_Overloaded_Lambda_Lambda_Lambda_80a82, dfs_index_bytes))
                as *mut SourceTextModule_InnerModuleEvaluation_Lambda_1404) = *handlers_4;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1404::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(internal_Module_Overloaded_Lambda_Lambda_Lambda_80a82, dfs_index_bytes))
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_1404,
                    UncheckedCast::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 3>>(module),
                );
            }
            Self::kEvaluating => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1393::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_1393,
                    DirectHandle::<Module_InState_SourceTextModule_5_4_6>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 4>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 4>,
                    >(module)),
                );
            }
            Self::kEvaluatingAsync => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1393::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_1393,
                    DirectHandle::<Module_InState_SourceTextModule_5_4_6>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(module)),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1393::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_1393,
                    DirectHandle::<Module_InState_SourceTextModule_5_4_6>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(module)),
                );
            }
            Self::kEvaluatedError => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1399::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_1399,
                    DirectHandle_InState_SourceTextModule_7::internal_new_T_674_f08ef(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 7>,
                    >(module)),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_13a3(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498,
        handlers_3: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516,
    ) -> bool {
        let kHandledMask: u32 = 112;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_532e2 = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_532e2);
            *(v_1 as *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498) = *handlers;
            *((v_1 as *mut u8).add(offset_of!(internal_Module_Overloaded_Lambda_Lambda_532e2, isolate_bytes_))
                as *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498,
                    DirectHandle_InState_SourceTextModule_4::internal_new_T_674_f08ef(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 4>,
                    >(module)),
                );
            }
            Self::kEvaluatingAsync => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(internal_Module_Overloaded_Lambda_Lambda_532e2, isolate_bytes_))
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516,
                    DirectHandle::<Module_InState_SourceTextModule_5_6>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(module)),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516::call(
                    (&raw mut overloaded as *mut u8)
                        .add(offset_of!(internal_Module_Overloaded_Lambda_Lambda_532e2, isolate_bytes_))
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516,
                    DirectHandle::<Module_InState_SourceTextModule_5_6>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(module)),
                );
            }
            Self::kEvaluatedError => {}
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_a0f9(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModule_ReadyForSyncExecution_Lambda_1693,
        handlers_3: *mut SourceTextModule_ReadyForSyncExecution_Lambda_1696,
    ) -> bool {
        let kHandledMask: u32 = 120;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_95954 = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_95954);
            *(v_1 as *mut SourceTextModule_ReadyForSyncExecution_Lambda_1696) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1696::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1696,
                    DirectHandle::<Module_InState_SourceTextModule_3_6>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 3>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 3>,
                    >(module)),
                );
            }
            Self::kEvaluating => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1693::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1693,
                    DirectHandle::<Module_InState_SourceTextModule_4_5>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 4>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 4>,
                    >(module)),
                );
            }
            Self::kEvaluatingAsync => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1693::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1693,
                    DirectHandle::<Module_InState_SourceTextModule_4_5>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 5>,
                    >(module)),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1696::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1696,
                    DirectHandle::<Module_InState_SourceTextModule_3_6>::internal_new_T_674_84c5b::<
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(UncheckedCast::<
                        SourceTextModule,
                        internal_Module_InState_25c13<SourceTextModule, 6>,
                    >(module)),
                );
            }
            Self::kEvaluatedError => {}
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_6816(
        module: Handle<SourceTextModule>,
        handlers: *mut SourceTextModule_GatherAvailableAncestors_Lambda_909,
        handlers_3: *mut SourceTextModule_GatherAvailableAncestors_Lambda_910,
    ) {
        let kHandledMask: u32 = 160;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_a53bf = {
            rt::local!(v_1, internal_Module_Overloaded_Lambda_Lambda_a53bf);
            *(v_1 as *mut SourceTextModule_GatherAvailableAncestors_Lambda_910) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                SourceTextModule_GatherAvailableAncestors_Lambda_910::call(
                    &raw mut overloaded as *const SourceTextModule_GatherAvailableAncestors_Lambda_910,
                    UncheckedCast::<SourceTextModule, internal_Module_InState_25c13<SourceTextModule, 5>>(module),
                );
                return;
            }
            Self::kEvaluated => {}
            Self::kEvaluatedError => return,
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }
}

impl<ModuleT: Copy> internal_Module_InState_909cf<ModuleT, 1, 2> {
    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: internal_Tagged_c3d49<ObjectHashTable>, mode: WriteBarrierMode) {
        Module::set_exports(this as *mut Module, value, mode);
    }
}

impl internal_Module_InState_25c13<SourceTextModule, 1> {
    #[inline]
    pub unsafe fn internal_set_exports_Tagged_ObjectHashTable_WriteBarrierMode_1e278(
        this: *mut Self,
        value: internal_Tagged_c3d49<ObjectHashTable>,
        mode: WriteBarrierMode,
    ) {
        Module::set_exports(this as *mut Module, value, mode);
    }
}

impl internal_Module_InState_25c13<SyntheticModule, 1> {
    #[inline]
    pub unsafe fn internal_set_exports_Tagged_ObjectHashTable_WriteBarrierMode_dd9fc(
        this: *mut Self,
        value: internal_Tagged_c3d49<ObjectHashTable>,
        mode: WriteBarrierMode,
    ) {
        Module::set_exports(&raw mut (*this).base.base, value, mode);
    }
}

impl Module_InState_SourceTextModule_2_3_4_5_6_7 {
    #[inline]
    pub unsafe fn set_star_exports(
        this: *mut Self,
        value: internal_Tagged_c3d49<ObjectHashTable>,
        mode: WriteBarrierMode,
    ) {
        Module::set_exports(this as *mut Module, value, mode);
    }

    #[inline]
    pub unsafe fn ExportsFinalized(this: *const Self) -> bool { Module::ExportsFinalized(this as *const Module) }
}

impl Module_InState_SourceTextModule_5_6 {
    #[inline]
    pub unsafe fn GetCycleRoot(this: *const Self) -> internal_Tagged_c3d49<SourceTextModule> {
        CheckedCast_SourceTextModule_518b(
            SourceTextModule::cycle_root(this as *const SourceTextModule),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetCycleRoot_Isolate_ptr(this: *const Self, isolate: *mut Isolate) -> Handle<SourceTextModule> {
        internal_handle_T_Isolate_ptr_72_3c72b::<SourceTextModule>(Self::GetCycleRoot(this), isolate)
    }
}

impl internal_Module_InState_25c13<SourceTextModule, 5> {
    #[inline]
    pub unsafe fn GetCycleRoot(this: *const Self) -> internal_Tagged_c3d49<SourceTextModule> {
        CheckedCast_SourceTextModule_518b(
            SourceTextModule::cycle_root(this as *const SourceTextModule),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetCycleRoot_Isolate_ptr(this: *const Self, isolate: *mut Isolate) -> Handle<SourceTextModule> {
        internal_handle_T_Isolate_ptr_72_3c72b::<SourceTextModule>(Self::GetCycleRoot(this), isolate)
    }

    #[inline]
    pub unsafe fn DecrementPendingAsyncDependencies(this: *mut Self) {
        SourceTextModule::DecrementPendingAsyncDependencies(this as *mut SourceTextModule);
    }
}

impl internal_Module_InState_25c13<SourceTextModule, 7> {
    #[inline]
    pub unsafe fn TryGetCycleRoot(this: *const Self, isolate: *mut Isolate) -> MaybeHandle<SourceTextModule> {
        let root = SourceTextModule::cycle_root(this as *const SourceTextModule);
        if IsTheHole_Tagged_HeapObject(root.base) {
            return MaybeHandle::<SourceTextModule>::new();
        }
        MaybeHandle::<SourceTextModule>::new_T_39::<SourceTextModule>(internal_handle_T_Isolate_ptr_72_3c72b::<
            SourceTextModule,
        >(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<SourceTextModule, TheHole>, SourceTextModule>(
                root,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        ))
    }
}

impl<const kStates0: i32> internal_Module_InState_25c13<SourceTextModule, kStates0> {
    #[inline]
    pub unsafe fn dfs_index(this: *const Self) -> i32 { SourceTextModule::dfs_index(this as *const SourceTextModule) }

    #[inline]
    pub unsafe fn dfs_ancestor_index(this: *const Self) -> i32 {
        SourceTextModule::dfs_ancestor_index(this as *const SourceTextModule)
    }

    #[inline]
    pub unsafe fn HasPendingAsyncDependencies(this: *mut Self) -> bool {
        SourceTextModule::HasPendingAsyncDependencies(this as *mut SourceTextModule)
    }
}

impl internal_Module_InState_25c13<SourceTextModule, 2> {
    #[inline]
    pub unsafe fn UpdateDfsAncestorIndex(this: *mut Self, child: DirectHandle_InState_SourceTextModule_2) {
        SourceTextModule::set_dfs_ancestor_index(
            this as *mut SourceTextModule,
            Self::dfs_ancestor_index(this)
                .min(Self::dfs_ancestor_index(child.op_arrow().internal_op_arrow_const_e867b().op_arrow())),
        );
    }
}

impl internal_Module_InState_25c13<SourceTextModule, 4> {
    #[inline]
    pub unsafe fn UpdateDfsAncestorIndex_DirectHandle_InState_SourceTextModule_4(
        this: *mut Self,
        child: DirectHandle_InState_SourceTextModule_4,
    ) {
        SourceTextModule::set_dfs_ancestor_index(
            this as *mut SourceTextModule,
            Self::dfs_ancestor_index(this)
                .min(Self::dfs_ancestor_index(child.op_arrow().internal_op_arrow_const_e867b().op_arrow())),
        );
    }

    #[inline]
    pub unsafe fn IncrementPendingAsyncDependencies(this: *mut Self) {
        SourceTextModule::IncrementPendingAsyncDependencies(this as *mut SourceTextModule);
    }
}

impl SourceTextModule {
    /// Appends a parent module to the async parent modules ArrayList of an
    /// async-evaluating module.
    #[inline]
    pub unsafe fn AddAsyncParentModule(
        isolate: *mut Isolate,
        module: DirectHandle<Module_InState_SourceTextModule_4_5>,
        parent: DirectHandle_InState_SourceTextModule_4,
    ) {
        let async_parent_modules = DirectHandle::<ArrayList>::internal_new_T_Isolate_ptr_439a9(
            Self::async_parent_modules(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self),
            isolate,
        );
        let new_array_list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            isolate,
            async_parent_modules,
            DirectHandle::<Object>::new_T_669::<internal_Module_InState_25c13<Self, 4>>(parent),
            allocation_type::kYoung,
        );
        Self::set_async_parent_modules(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            new_array_list.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns a SourceTextModule, the
    /// ith parent in depth first traversal order of a given async child.
    #[inline]
    pub unsafe fn GetAsyncParentModule(this: *mut Self, isolate: *mut Isolate, index: u32) -> Handle<Self> {
        let module = Handle::<Self>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
                TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    Self::async_parent_modules(this).op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        module
    }

    /// Returns the number of async parent modules for a given async child.
    #[inline]
    pub unsafe fn AsyncParentModuleCount(this: *mut Self) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
            Self::async_parent_modules(this).op_arrow(),
        ))
    }

    #[inline]
    pub unsafe fn HasAsyncEvaluationOrdinal(this: *const Self) -> bool {
        Self::async_evaluation_ordinal(this) >= Self::kFirstAsyncEvaluationOrdinal
    }

    #[inline]
    pub unsafe fn HasPendingAsyncDependencies(this: *mut Self) -> bool { Self::pending_async_dependencies(this) > 0 }

    #[inline]
    pub unsafe fn IncrementPendingAsyncDependencies(this: *mut Self) {
        Self::set_pending_async_dependencies(this, Self::pending_async_dependencies(this).wrapping_add(1));
    }

    #[inline]
    pub unsafe fn DecrementPendingAsyncDependencies(this: *mut Self) {
        Self::set_pending_async_dependencies(this, Self::pending_async_dependencies(this).wrapping_sub(1));
    }
}

impl Module {
    #[inline]
    pub unsafe fn exports(this: *const Self) -> internal_Tagged_c3d49<ObjectHashTable> {
        (*this).exports_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: internal_Tagged_c3d49<ObjectHashTable>, mode: WriteBarrierMode) {
        rt::check!(!Self::ExportsFinalized(this), V8_Fatal, c"!ExportsFinalized()");
        <TaggedMember<ObjectHashTable>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).exports_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> i32 { (*this).hash_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_hash(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).hash_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> Module_Status { (*this).status_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_status(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_Tagged_Smi(
            &raw mut (*this).status_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn module_namespace(this: *const Self) -> Tagged_Union_Cell_Undefined {
        (*this).module_namespace_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_module_namespace(this: *mut Self, value: Tagged_Union_Cell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_Cell_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).module_namespace_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn deferred_module_namespace(this: *const Self) -> Tagged_Union_Cell_Undefined {
        (*this).deferred_module_namespace_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_deferred_module_namespace(
        this: *mut Self,
        value: Tagged_Union_Cell_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Cell_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).deferred_module_namespace_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// Once a module namespace (normal or deferred) has been created in
    /// GetModuleNamespace, all star exports have been fetched and {exports} is
    /// finalized (must not be mutated or rehashed as ICs index into it).
    #[inline]
    pub unsafe fn ExportsFinalized(this: *const Self) -> bool {
        let res = (!IsUndefined_Tagged_HeapObject(Self::module_namespace(this).base)
            && IsJSModuleNamespace(Cell::value(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Cell, Undefined>, Cell>(
                    Self::module_namespace(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )))
            || (!IsUndefined_Tagged_HeapObject(Self::deferred_module_namespace(this).base)
                && IsJSModuleNamespace(Cell::value(
                    internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Cell, Undefined>, Cell>(
                        Self::deferred_module_namespace(this),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )));
        res
    }
}

impl JSModuleNamespace {
    #[inline]
    pub unsafe fn module(this: *const Self) -> internal_Tagged_c3d49<Module> {
        (*this).module_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_module(this: *mut Self, value: internal_Tagged_c3d49<Module>, mode: WriteBarrierMode) {
        <TaggedMember<Module>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).module_,
            &raw mut (*this).base.base.base.base.base,
            value,
            mode,
        );
    }
}

impl Module {
    #[inline]
    pub unsafe fn exception(this: *const Self) -> Tagged_Object { (*this).exception_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_exception(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(&raw mut (*this).exception_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn top_level_capability(this: *const Self) -> Tagged_Union_JSPromise_Undefined {
        (*this).top_level_capability_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_top_level_capability(
        this: *mut Self,
        value: Tagged_Union_JSPromise_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_JSPromise_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).top_level_capability_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// Human-readable name of [status]; "<invalid>" for out-of-range values.
    pub unsafe fn StatusString(status: Module_Status) -> *const i8 {
        match status {
            Self::kUnlinked => return c"Unlinked".as_ptr(),
            Self::kPreLinking => return c"PreLinking".as_ptr(),
            Self::kLinking => return c"Linking".as_ptr(),
            Self::kLinked => return c"Linked".as_ptr(),
            Self::kEvaluating => return c"Evaluating".as_ptr(),
            Self::kEvaluatingAsync => return c"EvaluatingAsync".as_ptr(),
            Self::kEvaluated => return c"Evaluated".as_ptr(),
            Self::kEvaluatedError => return c"EvaluatedError".as_ptr(),
            _ => {}
        }
        // Reached only with a corrupted status; this function is used to report
        // exactly that, so it must not crash itself.
        c"<invalid>".as_ptr()
    }

    /// Crashes with a message naming [status] and the statuses in [handled_mask],
    /// in release builds too, so that a module reaching a MatchState in an
    /// unexpected state produces a diagnosable crash signature.
    pub unsafe fn FatalUnexpectedStatus(status: Module_Status, status_mask: u32) -> ! {
        rt::local!(expected, stringstream);
        stringstream::ctor(expected);
        let _expected = rt::guard(expected);
        let mut s = Self::kFirst;
        while s <= Self::kLast {
            'next: {
                if (status_mask & 1u32.wrapping_shl(s as u32)) == 0 {
                    break 'next;
                }
                if {
                    rt::temp!(t_1, basic_string<i8>);
                    stringstream::str__const(t_1.p(), expected);
                    !<basic_string<i8>>::__Cr_empty_const_672c8(t_1.live())
                } {
                    op_shl_char_traits_i8_i8_ptr(
                        (expected as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c", ".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(
                    (expected as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    Self::StatusString(s),
                );
            }
            s += 1;
        }
        // Multi-argument FATAL keeps its message in all build modes, so the crash
        // signature names the offending state.
        {
            rt::temp!(t_2, basic_string<i8>);
            V8_Fatal(
                c"Module in unexpected status %s (%d), expected one of {%s}".as_ptr(),
                rt::va!(
                    Self::StatusString(status),
                    status,
                    <basic_string<i8>>::__Cr_data_2ff9e({
                        stringstream::str__const(t_2.p(), expected);
                        t_2.live()
                    })
                ),
            )
        }
    }

    pub unsafe fn SetStatusInternal(this: *mut Self, new_status: Module_Status) { Self::set_status(this, new_status); }

    pub unsafe fn RecordErrorInternal(this: *mut Self, isolate: *mut Isolate, error: Tagged_Object) {
        let mut self_ = <internal_Tagged_c3d49<SourceTextModule>>::new();
        if TryCast_SourceTextModule_Module_Tagged(<internal_Tagged_c3d49<Self>>::new_T(this), &raw mut self_) {
            // Revert to minimal SFI in case we have already been instantiating or
            // evaluating.
            SourceTextModule::set_code(
                self_.op_arrow(),
                <internal_Tagged_351e1<Union_1fd9>>::internal_new_T_674_418ab::<SharedFunctionInfo>(
                    SourceTextModule::GetSharedFunctionInfo(self_.op_arrow()),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::SetStatusInternal(this, Self::kEvaluatedError);
        if Isolate::is_catchable_by_javascript(isolate, error) {
            Self::set_exception(this, error, UPDATE_WRITE_BARRIER);
        } else {
            // v8::TryCatch uses `null` for termination exceptions.
            Self::set_exception(
                this,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    pub unsafe fn ResetGraph(mut isolate: *mut Isolate, module: Handle<Self>) {
        Self::internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_69f67(
            module,
            &mut Module_ResetGraph_Lambda_146 { _empty: 0 },
            &mut Module_ResetGraph_Lambda_155 { isolate: &raw mut isolate },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_ResetGraph_Lambda_146 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_ResetGraph_Lambda_155 {
    pub isolate: *mut *mut Isolate,
}

impl Module_ResetGraph_Lambda_155 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle<Module_InState_Module_1_2>) {
        let mut stm = DirectHandle::<SourceTextModule>::new();
        if !TryCast_SourceTextModule_61f1(m, &raw mut stm) {
            Module::Reset(*(*this).isolate, m);
            return;
        }
        // Reset() clears requested_modules, so read it beforehand.
        let requested_modules = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            SourceTextModule::requested_modules(stm.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            *(*this).isolate,
        );
        Module::Reset(*(*this).isolate, m);
        let requested_modules_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..requested_modules_len {
            let descendant = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    requested_modules.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                *(*this).isolate,
            );
            let mut requested_module = Handle::<Module>::new();
            if TryCast_Module_Object_Handle(descendant, &raw mut requested_module) {
                Module::ResetGraph(*(*this).isolate, requested_module);
            } else {
                // Source phase imports store a JSReceiver (e.g. WasmModuleObject)
                // in requested_modules. Pre-linking entries are Undefined.
                rt::check!(
                    IsUndefined(descendant.internal_op_deref_const_2e33d())
                        || IsJSReceiver(descendant.internal_op_deref_const_2e33d()),
                    V8_Fatal,
                    c"IsUndefined(*descendant) || IsJSReceiver(*descendant)"
                );
            }
        }
    }
}

impl Module {
    /// Set module's status back to kUnlinked and reset other internal state.
    /// This is used when instantiation fails.
    pub unsafe fn Reset(isolate: *mut Isolate, module: DirectHandle<Module_InState_Module_1_2>) {
        // The namespace cells could have been created during ResolveExport for
        // 'export * as ns', reset them here.
        Self::set_module_namespace(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Tagged_Union_Cell_Undefined::internal_new_T_674_75701::<Undefined>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_deferred_module_namespace(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Tagged_Union_Cell_Undefined::internal_new_T_674_75701::<Undefined>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        let mut stm = DirectHandle::<Module_InState_SourceTextModule_1_2>::new();
        if !TryCast_cbd9(module, &raw mut stm) {
            let exports = DirectHandle::<ObjectHashTable>::internal_new_T_674_f08ef(HashTable::<ObjectHashTable, ObjectHashTableShape>::internal_New_Isolate_ptr_u32_AllocationType_MinimumCapacity__bd885::<{ kEntrySize }, { kElementsStartIndex }>(isolate, *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(SyntheticModule::export_names(internal_Cast_T_SourceLocation_520_d1ea1::<Module_InState_Module_1_2, SyntheticModule>(module.internal_op_deref_const_6bcd5(), SourceLocation::CurrentIfDebug()).op_arrow()).op_arrow() as *const FixedArrayBase)), allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY));
            Module_InState_Module_1_2::set_exports(
                module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                exports.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            Self::TransitionStatus_0_DirectHandle_Module_1_2(module);
            return;
        }
        let exports = DirectHandle::<ObjectHashTable>::internal_new_T_674_f08ef(HashTable::<ObjectHashTable, ObjectHashTableShape>::internal_New_Isolate_ptr_u32_AllocationType_MinimumCapacity__bd885::<{ kEntrySize }, { kElementsStartIndex }>(isolate, *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(SourceTextModule::regular_exports(stm.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const SourceTextModule).op_arrow() as *const FixedArrayBase)), allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY));
        SourceTextModule::Reset(isolate, stm);
        Module_InState_Module_1_2::set_exports(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            exports.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::TransitionStatus_0_DirectHandle_Module_1_2(module);
    }

    /// The exception in the case {status} is kEvaluatedError.
    pub unsafe fn GetException(this: *mut Self) -> Tagged_Object { Self::exception(this) }

    pub unsafe fn ResolveExport(
        isolate: *mut Isolate,
        module: Handle<Self>,
        module_specifier: DirectHandle<String_>,
        export_name: Handle<String_>,
        loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut Module_ResolveSet,
    ) -> MaybeHandle<Cell> {
        let mut stm = Handle::<SourceTextModule>::new();
        if TryCast_SourceTextModule_Module_Handle(module, &raw mut stm) {
            SourceTextModule::ResolveExport(
                isolate,
                CheckedCast_Handle_SourceTextModule::<1, 2, 3>(stm, SourceLocation::CurrentIfDebug()),
                module_specifier,
                export_name,
                loc,
                must_resolve,
                resolve_set,
            )
        } else {
            SyntheticModule::ResolveExport(
                isolate,
                DirectHandle::<Module_InState_SyntheticModule_1_2_3_5_6_7>::internal_new_T_674_f08ef(CheckedCast_888e(
                    module,
                    SourceLocation::CurrentIfDebug(),
                )),
                module_specifier,
                DirectHandle::<String_>::internal_new_T_674_f08ef(export_name),
                loc,
                must_resolve,
            )
        }
    }

    /// Implementation of spec operation ModuleDeclarationInstantiation.
    /// Returns false if an exception occurred during instantiation, true
    /// otherwise. (In the case where the callback throws an exception, that
    /// exception is propagated.)
    pub unsafe fn Instantiate(
        isolate: *mut Isolate,
        module: Handle<Self>,
        context: Local<Context>,
        callbacks: *const Module_UserResolveCallbacks,
    ) -> bool {
        if !Self::PrepareInstantiate(isolate, module, context, callbacks) {
            Self::ResetGraph(isolate, module);
            return false;
        }
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"Instantiate".as_ptr());
        let _zone = rt::guard(zone);
        let mut stack = ZoneForwardList::<Handle_InState_SourceTextModule_2>::new(zone);
        let _stack = rt::guard(&raw mut stack);
        let mut dfs_index: u32 = 0;
        let mut max_depth: u32 = 0;
        if !Self::FinishInstantiate(isolate, module, &raw mut stack, &raw mut dfs_index, zone, 1, &raw mut max_depth) {
            Self::ResetGraph(isolate, module);
            return false;
        }
        Histogram::AddSample(Counters::esm_modules_per_page(Isolate::counters(isolate)), dfs_index as i32);
        Histogram::AddSample(Counters::esm_import_graph_depth(Isolate::counters(isolate)), max_depth as i32);
        true
    }

    pub unsafe fn PrepareInstantiate(
        mut isolate: *mut Isolate,
        module: Handle<Self>,
        mut context: Local<Context>,
        callbacks: *const Module_UserResolveCallbacks,
    ) -> bool {
        Self::internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_1bf1b(
            module,
            &mut Module_PrepareInstantiate_Lambda_270 { _empty: 0 },
            &mut Module_PrepareInstantiate_Lambda_272 {
                isolate: &raw mut isolate,
                context: &raw mut context,
                callbacks,
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_PrepareInstantiate_Lambda_270 {
    pub _empty: u8,
}

impl Module_PrepareInstantiate_Lambda_270 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<internal_Module_InState_2d25d<1>>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_PrepareInstantiate_Lambda_272 {
    pub isolate: *mut *mut Isolate,
    pub context: *mut Local<Context>,
    pub callbacks: *const Module_UserResolveCallbacks,
}

impl Module_PrepareInstantiate_Lambda_272 {
    #[inline]
    pub unsafe fn call(this: *const Self, unlinked: Handle_InState_Module_0) -> bool {
        let pre_linking = Module::internal_TransitionStatus_T_221_8309b::<Module, 0, 1>(unlinked);
        let mut stack_check = StackLimitCheck::new(*(*this).isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return false;
        }
        let mut stm = Handle_InState_SourceTextModule_1::new();
        if internal_TryCast_T_T_281_93b7f::<1>(pre_linking, &raw mut stm) {
            SourceTextModule::PrepareInstantiate(
                *(*this).isolate,
                DirectHandle_InState_SourceTextModule_1::internal_new_T_674_f08ef(stm),
                *(*this).context,
                (*this).callbacks,
            )
        } else {
            SyntheticModule::PrepareInstantiate(
                *(*this).isolate,
                DirectHandle_InState_SyntheticModule_1::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<
                        internal_Module_InState_25c13<Module, 1>,
                        internal_Module_InState_25c13<SyntheticModule, 1>,
                    >(pre_linking, SourceLocation::CurrentIfDebug()),
                ),
                *(*this).context,
            )
        }
    }
}

impl Module {
    pub unsafe fn FinishInstantiate(
        mut isolate: *mut Isolate,
        module: Handle<Self>,
        mut stack: *mut ZoneForwardList<Handle_InState_SourceTextModule_2>,
        mut dfs_index: *mut u32,
        mut zone: *mut Zone,
        mut depth: u32,
        mut max_depth: *mut u32,
    ) -> bool {
        if !max_depth.is_null() {
            *max_depth = (*max_depth).max(depth);
        }
        Self::internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_e9db5(
            module,
            &mut Module_FinishInstantiate_Lambda_295 { _empty: 0 },
            &mut Module_FinishInstantiate_Lambda_297 {
                isolate: &raw mut isolate,
                stack: &raw mut stack,
                dfs_index: &raw mut dfs_index,
                zone: &raw mut zone,
                depth: &raw mut depth,
                max_depth: &raw mut max_depth,
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_FinishInstantiate_Lambda_295 {
    pub _empty: u8,
}

impl Module_FinishInstantiate_Lambda_295 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: DirectHandle<internal_Module_InState_2d25d<2>>) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_FinishInstantiate_Lambda_297 {
    pub isolate: *mut *mut Isolate,
    pub stack: *mut *mut ZoneForwardList<Handle_InState_SourceTextModule_2>,
    pub dfs_index: *mut *mut u32,
    pub zone: *mut *mut Zone,
    pub depth: *mut u32,
    pub max_depth: *mut *mut u32,
}

impl Module_FinishInstantiate_Lambda_297 {
    #[inline]
    pub unsafe fn call(this: *const Self, pre_linking: Handle_InState_Module_1) -> bool {
        let mut stack_check = StackLimitCheck::new(*(*this).isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return false;
        }
        let mut stm = Handle_InState_SourceTextModule_1::new();
        if internal_TryCast_T_T_281_93b7f::<1>(pre_linking, &raw mut stm) {
            SourceTextModule::FinishInstantiate(
                *(*this).isolate,
                stm,
                *(*this).stack,
                *(*this).dfs_index,
                *(*this).zone,
                *(*this).depth,
                *(*this).max_depth,
            )
        } else {
            SyntheticModule::FinishInstantiate(
                *(*this).isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<
                    internal_Module_InState_25c13<Module, 1>,
                    internal_Module_InState_25c13<SyntheticModule, 1>,
                >(pre_linking, SourceLocation::CurrentIfDebug()),
            )
        }
    }
}

impl Module {
    /// Implementation of spec operation ModuleEvaluation. Returns the module's
    /// top-level capability promise, or an empty handle with the exception
    /// pending if evaluation was aborted by a termination exception or a
    /// synthetic module's evaluation steps threw. If |debug_event| is false,
    /// rejecting the capability is not reported to the debugger. If |body_threw|
    /// is given, it is set to true when a module body threw during this
    /// evaluation.
    /// https://tc39.es/ecma262/#sec-moduleevaluation
    pub unsafe fn Evaluate(
        mut isolate: *mut Isolate,
        mut module: Handle<Self>,
        mut debug_event: bool,
        mut body_threw: *mut bool,
    ) -> MaybeDirectHandle<JSPromise> {
        // 2. Assert: module.[[Status]] is one of LINKED, EVALUATING-ASYNC, or
        //    EVALUATED.
        // 3. If module.[[Status]] is either EVALUATING-ASYNC or EVALUATED, then
        // A synthetic module has no dependencies, so it is its own cycle root.
        let mut stm = Handle::<SourceTextModule>::new();
        if TryCast_SourceTextModule_Module_Handle(module, &raw mut stm) {
            module = Self::MatchState_Handle_cbe7(
                stm,
                &mut Module_Evaluate_Lambda_330 { _empty: 0 },
                &mut Module_Evaluate_Lambda_334 { isolate: &raw mut isolate },
                &mut Module_Evaluate_Lambda_341 { isolate: &raw mut isolate },
            );
        }
        // 4. If module.[[TopLevelCapability]] is not EMPTY, then
        //    a. Return module.[[TopLevelCapability]].[[Promise]].
        if IsJSPromise_Tagged_HeapObject(
            Self::top_level_capability(module.internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            let capability = DirectHandle::<JSPromise>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSPromise, Undefined>, JSPromise>(
                    Self::top_level_capability(module.internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            return MaybeDirectHandle::<JSPromise>::new_T_259::<JSPromise>(capability);
        }
        // If module.[[TopLevelCapability]] is EMPTY for an already-evaluating or
        // already-evaluated module, steps 6-11 of #sec-moduleevaluation allocate and
        // store a new capability on `module` and call InnerModuleEvaluation(module,
        // stack, 0), which immediately returns in step 2 (#sec-innermoduleevaluation)
        // without modifying `stack`:
        //   - EVALUATING-ASYNC: step 2.a returns NormalCompletion(0); step 10.c is
        //     skipped; step 11 returns the pending capability.
        //   - EVALUATED (no error): step 2.a returns NormalCompletion(0); step
        //     10.c.iii resolves the capability with undefined; step 11 returns it.
        //   - EVALUATED (errored): step 2.b returns module.[[EvaluationError]] with
        //     `stack` empty; step 9.d rejects the capability with the error; step 11
        //     returns it.
        Self::MatchState_Handle_Module_4d4c(
            module,
            &mut Module_Evaluate_Lambda_386 { isolate: &raw mut isolate },
            &mut Module_Evaluate_Lambda_396 { isolate: &raw mut isolate },
            &mut Module_Evaluate_Lambda_414 { isolate: &raw mut isolate, debug_event: &raw mut debug_event },
            &mut Module_Evaluate_Lambda_433 {
                isolate: &raw mut isolate,
                debug_event: &raw mut debug_event,
                body_threw: &raw mut body_threw,
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_330 {
    pub _empty: u8,
}

impl Module_Evaluate_Lambda_330 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: Handle_InState_SourceTextModule_3) -> Handle<Module> {
        Handle::<Module>::new_T_172::<internal_Module_InState_25c13<SourceTextModule, 3>>(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_334 {
    pub isolate: *mut *mut Isolate,
}

impl Module_Evaluate_Lambda_334 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle<Module_InState_SourceTextModule_5_6>) -> Handle<Module> {
        // a. If module.[[CycleRoot]] is not EMPTY, then
        //   i. Set module to module.[[CycleRoot]].
        Handle::<Module>::new_T_172::<SourceTextModule>(Module_InState_SourceTextModule_5_6::GetCycleRoot_Isolate_ptr(
            m.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            *(*this).isolate,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_341 {
    pub isolate: *mut *mut Isolate,
}

impl Module_Evaluate_Lambda_341 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: Handle_InState_SourceTextModule_7) -> Handle<Module> {
        // a. If module.[[CycleRoot]] is not EMPTY, then
        //   i. Set module to module.[[CycleRoot]].
        let mut cycle_root = Handle::<SourceTextModule>::new();
        if internal_Module_InState_25c13::<SourceTextModule, 7>::TryGetCycleRoot(
            m.internal_op_arrow_const_e867b().op_arrow(),
            *(*this).isolate,
        )
        .internal_ToHandle_T_const_64_1503d(&raw mut cycle_root)
        {
            return Handle::<Module>::new_T_172::<SourceTextModule>(cycle_root);
        }
        // b. Else,
        //   i. Assert: module.[[Status]] is EVALUATED and
        //      module.[[EvaluationError]] is a throw completion.
        Handle::<Module>::new_T_172::<internal_Module_InState_25c13<SourceTextModule, 7>>(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_386 {
    pub isolate: *mut *mut Isolate,
}

impl Module_Evaluate_Lambda_386 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_Module_5) -> MaybeDirectHandle<JSPromise> {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromise(
            Isolate::factory(*(*this).isolate),
            DirectHandle::<Object>::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::internal_new_T_674_418ab::<JSPromise>(
                capability.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.a returns 0.
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle::<JSPromise>::new_T_259::<JSPromise>(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_396 {
    pub isolate: *mut *mut Isolate,
}

impl Module_Evaluate_Lambda_396 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_Module_6) -> MaybeDirectHandle<JSPromise> {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromise(
            Isolate::factory(*(*this).isolate),
            DirectHandle::<Object>::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::internal_new_T_674_418ab::<JSPromise>(
                capability.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.a returns 0.
        // 10.c.iii. Perform ! Call(capability.[[Resolve]], undefined,
        //                          « undefined »).
        if JSPromise::Resolve(
            capability,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .base
        .is_null()
        {
            Module::set_top_level_capability(
                m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
                Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(
                    ReadOnlyRoots::new_Isolate_ptr(*(*this).isolate).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::<JSPromise>::new();
        }
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle::<JSPromise>::new_T_259::<JSPromise>(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_414 {
    pub isolate: *mut *mut Isolate,
    pub debug_event: *mut bool,
}

impl Module_Evaluate_Lambda_414 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_Module_7) -> MaybeDirectHandle<JSPromise> {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle::<JSPromise>::internal_new_T_674_f08ef(Factory::NewJSPromise(
            Isolate::factory(*(*this).isolate),
            DirectHandle::<Object>::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::internal_new_T_674_418ab::<JSPromise>(
                capability.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.b returns module.[[EvaluationError]].
        // 9.d. Perform ! Call(capability.[[Reject]], undefined,
        //                     « result.[[Value]] »).
        if JSPromise::Reject(
            capability,
            direct_handle_Object(
                Module::GetException(m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module),
                *(*this).isolate,
            ),
            *(*this).debug_event,
        )
        .base
        .is_null()
        {
            Module::set_top_level_capability(
                m.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
                Tagged_Union_JSPromise_Undefined::internal_new_T_674_75701::<Undefined>(
                    ReadOnlyRoots::new_Isolate_ptr(*(*this).isolate).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::<JSPromise>::new();
        }
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle::<JSPromise>::new_T_259::<JSPromise>(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_433 {
    pub isolate: *mut *mut Isolate,
    pub debug_event: *mut bool,
    pub body_threw: *mut *mut bool,
}

impl Module_Evaluate_Lambda_433 {
    #[inline]
    pub unsafe fn call(this: *const Self, linked: Handle_InState_Module_3) -> MaybeDirectHandle<JSPromise> {
        let mut stm = Handle_InState_SourceTextModule_3::new();
        if internal_TryCast_T_T_281_93b7f::<3>(linked, &raw mut stm) {
            SourceTextModule::Evaluate(*(*this).isolate, stm, *(*this).debug_event, *(*this).body_threw)
        } else {
            SyntheticModule::Evaluate(
                *(*this).isolate,
                DirectHandle_InState_SyntheticModule_3::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<
                        internal_Module_InState_25c13<Module, 3>,
                        internal_Module_InState_25c13<SyntheticModule, 3>,
                    >(linked, SourceLocation::CurrentIfDebug()),
                ),
            )
        }
    }
}

impl Module {
    /// Implementation of spec abstract operation EvaluateModuleSync. Throws and
    /// returns false if the module is not ready for synchronous execution or if
    /// evaluation rejects.
    /// https://tc39.es/proposal-defer-import-eval/#sec-EvaluateModuleSync
    pub unsafe fn EvaluateModuleSync(isolate: *mut Isolate, module: Handle<Self>) -> bool {
        // 2. If ReadyForSyncExecution(module) is false, throw a TypeError exception.
        {
            rt::local!(zone, Zone);
            Zone::ctor(zone, Isolate::allocator(isolate), c"EvaluateModuleSync".as_ptr());
            let _zone = rt::guard(zone);
            rt::local!(seen_modules, UnorderedModuleSet);
            UnorderedModuleSet::ctor(seen_modules, zone);
            let _seen_modules = rt::guard(seen_modules);
            if !SourceTextModule::ReadyForSyncExecution(isolate, module, seen_modules) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kNotReadyForSyncExec)
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return false;
            }
        }
        // A side-effect-free debug-evaluate must not start the evaluation.
        if Isolate::debug_execution_mode(isolate) == DebugInfo::kSideEffects {
            Debug::FailSideEffectCheckForDeferredModuleEvaluation(Isolate::debug(isolate));
            return false;
        }
        // 3. Let promise be module.Evaluate().
        // The capability is internal and its result is thrown again below, so
        // rejecting it is not a debug event.
        let mut promise = DirectHandle::<JSPromise>::new();
        let mut body_threw = false;
        if !Self::Evaluate(isolate, module, /* debug_event */ false, &raw mut body_threw)
            .internal_ToHandle_T_const_282_87837(&raw mut promise)
        {
            return false;
        }
        // 4. Assert: promise.[[PromiseState]] is either FULFILLED or REJECTED.
        // 5. If promise.[[PromiseState]] is REJECTED, then
        if JSPromise::status(promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == Promise::kRejected {
            // a. If promise.[[PromiseIsHandled]] is false, perform
            //    HostPromiseRejectionTracker(promise, "handle").
            if !JSPromise::has_handler(promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                Isolate::ReportPromiseReject(
                    isolate,
                    promise,
                    DirectHandle::<Object>::new(),
                    kPromiseHandlerAddedAfterReject,
                );
                if Isolate::CheckTerminationAfterCallback(isolate) {
                    return false;
                }
            }
            // b. Set promise.[[PromiseIsHandled]] to true.
            JSPromise::set_has_handler(promise.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
            // c. Throw promise.[[PromiseResult]].
            // If a module body threw during this evaluation, the debugger already
            // reported the exception at its original throw site.
            let mut suppress_debug =
                __Cr_optional_695cf::<SuppressDebug, __optional_move_base_SuppressDebug_0>::__Cr_new_5e35f();
            let _suppress_debug = rt::guard(&raw mut suppress_debug);
            if body_threw {
                __Cr_optional_695cf::<SuppressDebug, __optional_move_base_SuppressDebug_0>::__Cr_emplace_Debug_ptr_0_Debug_ptr_ref_467_6d4e3(&raw mut suppress_debug, &mut Isolate::debug(isolate));
            }
            Isolate::Throw(
                isolate,
                JSPromise::result(promise.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        // 6. Return UNUSED.
        true
    }

    /// Get the namespace object for [module].  If it doesn't exist yet, it is
    /// created.
    pub unsafe fn GetModuleNamespaceCell(
        isolate: *mut Isolate,
        module: Handle<Self>,
        phase: ModuleImportPhase,
    ) -> Handle<Cell> {
        let maybe_cell = Tagged_Object::new_TaggedImpl_1_usize(
            (if phase == module_import_phase::kEvaluation {
                Self::module_namespace(module.internal_op_arrow_const_e867b().op_arrow())
            } else {
                Self::deferred_module_namespace(module.internal_op_arrow_const_e867b().op_arrow())
            })
            .base
            .base,
        );
        if !IsUndefined(maybe_cell) {
            return internal_handle_T_Isolate_ptr_72_3c72b::<Cell>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(
                    maybe_cell,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        }
        let cell = Factory::NewCell(Isolate::factory(isolate));
        if phase == module_import_phase::kEvaluation {
            Self::set_module_namespace(
                module.internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Cell_Undefined::internal_new_T_674_418ab::<Cell>(cell.internal_op_deref_const_a21ff()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_deferred_module_namespace(
                module.internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_Cell_Undefined::internal_new_T_674_418ab::<Cell>(cell.internal_op_deref_const_a21ff()),
                UPDATE_WRITE_BARRIER,
            );
        }
        cell
    }

    pub unsafe fn GetModuleNamespace(
        mut isolate: *mut Isolate,
        module: Handle<Self>,
        phase: ModuleImportPhase,
    ) -> DirectHandle<JSModuleNamespace> {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let ns_cell =
            DirectHandle::<Cell>::internal_new_T_674_f08ef(Self::GetModuleNamespaceCell(isolate, module, phase));
        let cur = Cell::value(ns_cell.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if !IsUndefined(cur) {
            return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSModuleNamespace>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSModuleNamespace>(
                    cur,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        }
        // Collect the export names.
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"GetModuleNamespace".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(visited, UnorderedModuleSet);
        UnorderedModuleSet::ctor(visited, zone);
        let _visited = rt::guard(visited);
        let mut stm = Handle::<SourceTextModule>::new();
        if TryCast_SourceTextModule_Module_Handle(module, &raw mut stm) {
            SourceTextModule::FetchStarExports(
                isolate,
                CheckedCast_Handle_SourceTextModule::<2, 3, 4>(stm, SourceLocation::CurrentIfDebug()),
                zone,
                visited,
            );
        }
        let exports = DirectHandle::<ObjectHashTable>::internal_new_T_Isolate_ptr_439a9(
            Self::exports(module.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let mut names = ZoneVector::<Handle<String_>>::new(zone);
        ZoneVector::<Handle<String_>>::internal_reserve_usize_5e1d3(
            &raw mut names,
            HashTableBase::NumberOfElements(
                exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
            ) as usize,
        );
        let mut skipped_then = false;
        let mut range_1 = HashTableBase::IterateEntries(
            exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut key = Tagged_Object::new();
                if !HashTable::<ObjectHashTable, ObjectHashTableShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_2025b::<DirectHandle<Object>, { kEntrySize }, { kElementsStartIndex }>(exports.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>, roots, i, &raw mut key) {
                    break 'next;
                }
                // https://tc39.es/proposal-defer-import-eval/#sec-getmodulenamespace
                // Deferred namespaces never expose a "then" export, so that awaiting
                // import.defer() resolves to the namespace itself.
                if phase == module_import_phase::kDefer && key.base.op_eq::<1>(roots.then_string().base.base.base) {
                    skipped_then = true;
                    break 'next;
                }
                ZoneVector::<Handle<String_>>::internal_push_back_T_ed28d(
                    &raw mut names,
                    &mut internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                            key,
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    ),
                );
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Sort them alphabetically.
        sort_Handle_String__ptr_Lambda(
            ZoneVector::<Handle<String_>>::begin(&raw mut names),
            ZoneVector::<Handle<String_>>::end(&raw mut names),
            Module_GetModuleNamespace_Lambda { isolate: &raw mut isolate },
        );
        // Create the namespace object (initially empty).
        let ns: DirectHandle<JSModuleNamespace> = if phase == module_import_phase::kEvaluation {
            Factory::NewJSModuleNamespace(Isolate::factory(isolate))
        } else {
            DirectHandle::<JSModuleNamespace>::new_T_669::<JSDeferredModuleNamespace>(
                Factory::NewJSDeferredModuleNamespace(Isolate::factory(isolate)),
            )
        };
        JSModuleNamespace::set_module(
            ns.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            module.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        Cell::set_value(
            ns_cell.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(ns.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        // Create the properties in the namespace object. Transition the object
        // to dictionary mode so that property addition is faster.
        let attr = DONT_DELETE;
        JSObject::NormalizeProperties(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSModuleNamespace>(ns),
            CLEAR_INOBJECT_PROPERTIES,
            ZoneVector::<Handle<String_>>::size(&raw const names) as i32,
            c"JSModuleNamespace".as_ptr(),
        );
        JSObject::NormalizeElements(isolate, DirectHandle::<JSObject>::new_T_669::<JSModuleNamespace>(ns));
        let module_namespace_property_accessor = DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(
            Factory::module_namespace_property_accessor(Isolate::factory(isolate)),
        );
        for name in rt::each(
            ZoneVector::<Handle<String_>>::begin(&raw mut names),
            ZoneVector::<Handle<String_>>::end(&raw mut names),
        ) {
            let mut index: u32 = 0;
            if String_::AsArrayIndex((*name).internal_op_arrow_const_e867b().op_arrow(), &raw mut index) {
                JSObject::SetNormalizedElement(
                    DirectHandle::<JSObject>::new_T_669::<JSModuleNamespace>(ns),
                    index,
                    DirectHandle::<Object>::new_T_669::<AccessorInfo>(module_namespace_property_accessor),
                    PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                        property_kind::kAccessor,
                        attr,
                        property_cell_type::kMutable,
                        0,
                    ),
                );
            } else {
                JSObject::SetNormalizedProperty(
                    DirectHandle::<JSObject>::new_T_669::<JSModuleNamespace>(ns),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(*name),
                    DirectHandle::<Object>::new_T_669::<AccessorInfo>(module_namespace_property_accessor),
                    PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                        property_kind::kAccessor,
                        attr,
                        property_cell_type::kMutable,
                        0,
                    ),
                )
                .Check();
            }
        }
        Maybe::<bool>::v8_ToChecked_const_dd023(&JSObject::PreventExtensions(
            isolate,
            DirectHandle::<JSObject>::new_T_669::<JSModuleNamespace>(ns),
            kThrowOnError,
        ));
        // Optimize the namespace object as a prototype, for two reasons:
        // - The object's map is guaranteed not to be shared. ICs rely on this.
        // - We can store a pointer from the map back to the namespace object.
        //   Turbofan can use this for inlining the access.
        JSObject::OptimizeAsPrototype(DirectHandle::<JSObject>::new_T_669::<JSModuleNamespace>(ns), true);
        let proto_info = Map::GetOrCreatePrototypeInfo_DirectHandle_JSReceiver(
            DirectHandle::<JSReceiver>::new_T_669::<JSModuleNamespace>(ns),
            isolate,
        );
        PrototypeInfo::set_module_namespace(
            proto_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_0862::internal_new_T_674_418ab::<JSModuleNamespace>(ns.internal_op_deref_const_6bcd5()),
            UPDATE_WRITE_BARRIER,
        );
        ns
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_GetModuleNamespace_Lambda {
    pub isolate: *mut *mut Isolate,
}

impl Module_GetModuleNamespace_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: Handle<String_>, b: Handle<String_>) -> bool {
        String_::Compare(
            *(*this).isolate,
            DirectHandle::<String_>::internal_new_T_674_f08ef(a),
            DirectHandle::<String_>::internal_new_T_674_f08ef(b),
        ) == comparison_result::kLessThan
    }
}

impl JSModuleNamespace {
    pub unsafe fn HasExport(this: *mut Self, isolate: *mut Isolate, name: DirectHandle<String_>) -> bool {
        let object = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                Module::exports(Self::module(this).op_arrow()).op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<String_>(name),
            ),
            isolate,
        );
        !IsTheHole(object.internal_op_deref_const_1a7e3())
    }

    /// Retrieve the value exported by [module] under the given [name]. If there is
    /// no such export, return Just(undefined). If the export is uninitialized,
    /// schedule an exception and return Nothing.
    pub unsafe fn GetExport(
        this: *mut Self,
        isolate: *mut Isolate,
        name: DirectHandle<String_>,
    ) -> MaybeDirectHandle<Object> {
        let object = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                Module::exports(Self::module(this).op_arrow()).op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<String_>(name),
            ),
            isolate,
        );
        if IsTheHole(object.internal_op_deref_const_1a7e3()) {
            return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Cell::value(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(
                    object.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            isolate,
        );
        if IsTdzHole(value.internal_op_deref_const_1a7e3()) {
            // According to https://tc39.es/ecma262/#sec-InnerModuleLinking
            // step 10 and
            // https://tc39.es/ecma262/#sec-source-text-module-record-initialize-environment
            // step 8-25, variables must be declared in Link. And according to
            // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-get-p-receiver,
            // here accessing uninitialized variable error should be thrown.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewReferenceError_MessageTemplate_T_1091_d8bc3::<String_>(
                        Isolate::factory(isolate),
                        message_template::kAccessedUninitializedVariable,
                        name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
    }

    /// Counts an access to a missing `default` export on the namespace [it] starts
    /// at, when that module has an `export * from '...'` statement. Such a
    /// `default` is absent today because `export *` skips it, but would resolve to
    /// the star-exported default (if it exists) under the export-star-default
    /// proposal (https://github.com/tc39/proposal-export-star-default).
    /// Called from [[Get]] and [[HasProperty]]. Only valid while [it] is in the
    /// LookupIterator::MODULE_NAMESPACE state.
    pub unsafe fn MaybeCountMissingDefaultWithStarExport(it: *mut LookupIterator) {
        if LookupIterator::IsElement(it) {
            return;
        }
        let isolate = LookupIterator::isolate(it);
        let default_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_default_string_79294(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        if LookupIterator::name(it)
            .internal_op_deref_const_6bcd5()
            .base
            .base
            .op_ne::<1>(default_string.internal_op_deref_const_6bcd5().base.base)
        {
            return;
        }
        let ns = LookupIterator::GetHolder::<Self>(it);
        if Self::HasExport(ns.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, default_string) {
            return;
        }
        let module = Self::module(ns.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if !IsSourceTextModule_Tagged_HeapObject(module.base) {
            return;
        }
        if !SourceTextModuleInfo::HasStarExports(
            SourceTextModule::info(
                internal_Cast_T_SourceLocation_520_d1ea1::<Module, SourceTextModule>(
                    module,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .op_arrow(),
        ) {
            return;
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kModuleNamespaceMissingDefaultWithStarExport);
    }

    /// Return the (constant) property attributes for the referenced property,
    /// which is assumed to correspond to an export. If the export is
    /// uninitialized, schedule an exception and return Nothing.
    pub unsafe fn GetPropertyAttributes(it: *mut LookupIterator) -> Maybe<u32> {
        let object = LookupIterator::GetHolder::<Self>(it);
        let name = internal_Cast_T_SourceLocation_520_cef79::<Name, String_>(
            LookupIterator::GetName(it),
            SourceLocation::CurrentIfDebug(),
        );
        let isolate = LookupIterator::isolate(it);
        let lookup = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                Module::exports(Self::module(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow())
                    .op_arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<String_>(name),
            ),
            isolate,
        );
        if IsTheHole(lookup.internal_op_deref_const_1a7e3()) {
            return v8_Just_T_148_b0ff5::<PropertyAttributes>(ABSENT);
        }
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Cell::value(
                internal_Cast_T_SourceLocation_520_cef79::<Object, Cell>(lookup, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            ),
            isolate,
        );
        if IsTdzHole(value.internal_op_deref_const_1a7e3()) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewReferenceError_MessageTemplate_T_1091_d8bc3::<String_>(
                        Isolate::factory(isolate),
                        message_template::kNotDefined,
                        name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return v8_Nothing_135_f3b17();
        }
        if IsJSDeferredModuleNamespace_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            v8_Just_T_148_b0ff5::<PropertyAttributes>(DONT_DELETE)
        } else {
            v8_Just_T_148_b0ff5::<PropertyAttributes>(LookupIterator::property_attributes(it))
        }
    }
}

impl JSDeferredModuleNamespace {
    /// https://tc39.es/proposal-defer-import-eval/#sec-GetModuleExportsList
    pub unsafe fn EvaluateModuleSync(isolate: *mut Isolate, holder: DirectHandle<Self>) {
        // Callers check isolate->has_exception().
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<bool>(&mut Module::EvaluateModuleSync(
            isolate,
            internal_handle_T_Isolate_ptr_72_3c72b::<Module>(
                JSModuleNamespace::module(
                    holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSModuleNamespace
                ),
                isolate,
            ),
        ))];
    }

    pub unsafe fn TriggersEvaluation(it: *mut LookupIterator) -> bool {
        let ns = LookupIterator::GetHolder::<JSModuleNamespace>(it);
        if IsJSDeferredModuleNamespace_Tagged_HeapObject(ns.internal_op_deref_const_6bcd5().base) {
            let isolate = LookupIterator::isolate(it);
            let name = LookupIterator::GetName(it);
            // https://tc39.es/proposal-defer-import-eval/#sec-IsSymbolLikeNamespaceKey
            if name
                .internal_op_deref_const_6bcd5()
                .base
                .base
                .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).then_string().base.base.base)
                || IsSymbol_Tagged_HeapObject(name.internal_op_deref_const_6bcd5().base)
            {
                return false;
            }
            return Module::status(
                JSModuleNamespace::module(ns.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ) != Module::kEvaluated;
        }
        false
    }
}

impl JSModuleNamespace {
    /// ES
    /// https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-defineownproperty-p-desc
    /// static
    pub unsafe fn DefineOwnProperty(
        isolate: *mut Isolate,
        object: DirectHandle<Self>,
        key: DirectHandle<Object>,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe<u32>,
    ) -> Maybe<bool> {
        // 1. If Type(P) is Symbol, return OrdinaryDefineOwnProperty(O, P, Desc).
        if IsSymbol(key.internal_op_deref_const_1a7e3()) {
            return JSReceiver::OrdinaryDefineOwnProperty_DirectHandle_Object(
                isolate,
                DirectHandle::<JSObject>::new_T_669::<Self>(object),
                key,
                desc,
                should_throw,
            );
        }
        // 2. Let current be ? O.[[GetOwnProperty]](P).
        rt::local!(lookup_key, PropertyKey);
        PropertyKey::internal_ctor_Isolate_ptr_T_171_d0afd::<Object>(lookup_key, isolate, key);
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<Self>(object),
            *lookup_key,
            LookupIterator::OWN,
        );
        let mut current = PropertyDescriptor::new();
        let has_own = JSReceiver::GetOwnPropertyDescriptor(it, &raw mut current);
        if has_own.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        // 3. If current is undefined, return false.
        // 4. If Desc.[[Configurable]] is present and has value true, return false.
        // 5. If Desc.[[Enumerable]] is present and has value false, return false.
        // 6. If ! IsAccessorDescriptor(Desc) is true, return false.
        // 7. If Desc.[[Writable]] is present and has value false, return false.
        // 8. If Desc.[[Value]] is present, return
        //    SameValue(Desc.[[Value]], current.[[Value]]).
        if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const has_own)
            || (PropertyDescriptor::has_configurable(desc) && PropertyDescriptor::configurable(desc))
            || (PropertyDescriptor::has_enumerable(desc) && !PropertyDescriptor::enumerable(desc))
            || PropertyDescriptor::IsAccessorDescriptor(desc)
            || (PropertyDescriptor::has_writable(desc) && !PropertyDescriptor::writable(desc))
            || (PropertyDescriptor::has_value(desc)
                && !Object::SameValue(
                    PropertyDescriptor::value(desc).internal_op_deref_const_fd519().base,
                    PropertyDescriptor::value(&raw const current).internal_op_deref_const_fd519().base,
                ))
        {
            if GetShouldThrow(isolate, should_throw) == kDontThrow {
                return v8_Just_T_148_b0ff5::<bool>(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                            Isolate::factory(isolate),
                            message_template::kRedefineDisallowed,
                            key,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }
}

impl Module {
    /// Returns if this module or any transitively requested module is [[Async]],
    /// i.e. has a top-level await.
    pub unsafe fn IsGraphAsync(this: *const Self, isolate: *mut Isolate) -> bool {
        // Only SourceTextModules may be async.
        if !Is_SourceTextModule(this as *const HeapObject) {
            return false;
        }
        let root = Cast_569::<Self, SourceTextModule>(this, SourceLocation::CurrentIfDebug());
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"IsGraphAsync".as_ptr());
        let _zone = rt::guard(zone);
        let bucket_count: usize = 2;
        rt::local!(visited, ZoneUnorderedSet_Tagged_SourceTextModule_Hash);
        ZoneUnorderedSet_Tagged_SourceTextModule_Hash::ctor(visited, zone, bucket_count);
        let _visited = rt::guard(visited);
        let mut worklist = ZoneVector::<internal_Tagged_c3d49<SourceTextModule>>::new(zone);
        unordered_set_2a12::insert_Tagged_SourceTextModule_ref(visited as *mut unordered_set_2a12, &raw const root);
        ZoneVector::<internal_Tagged_c3d49<SourceTextModule>>::internal_push_back_T_8c5cf(
            &raw mut worklist,
            &raw const root,
        );
        loop {
            let current = *ZoneVector::<internal_Tagged_c3d49<SourceTextModule>>::back(&raw mut worklist);
            ZoneVector::<internal_Tagged_c3d49<SourceTextModule>>::internal_pop_back_25ff7(&raw mut worklist);
            if SourceTextModule::has_toplevel_await(current.op_arrow()) {
                return true;
            }
            let requested_modules = SourceTextModule::requested_modules(current.op_arrow());
            let requested_modules_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                &mut FixedArrayBase::ulength(requested_modules.op_arrow() as *const FixedArrayBase),
            );
            for i in 0..requested_modules_len {
                let raw_descendant = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    requested_modules.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                // The current module must have been linked as the root has been linked.
                // If the request is a source phase import, the descendant can be a
                // JavaScript object, and it can not be async. Skip it.
                // If the request is an evaluation phase import, the descendant can be
                // either a SourceTextModule or a SyntheticModule. Visit it if it is a
                // SourceTextModule.
                if IsSourceTextModule(raw_descendant) {
                    let descendant = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SourceTextModule>(
                        raw_descendant,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let cycle = !unordered_set_2a12::insert_Tagged_SourceTextModule_ref(
                        visited as *mut unordered_set_2a12,
                        &raw const descendant,
                    )
                    .second;
                    if !cycle {
                        ZoneVector::<internal_Tagged_c3d49<SourceTextModule>>::internal_push_back_T_8c5cf(
                            &raw mut worklist,
                            &raw const descendant,
                        );
                    }
                }
            }
            if ZoneVector::<internal_Tagged_c3d49<SourceTextModule>>::empty(&raw const worklist) {
                break;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module {
    pub base: HeapObject,
    pub exports_: TaggedMember<ObjectHashTable>,
    pub hash_: TaggedMember<Smi>,
    pub status_: TaggedMember<Smi>,
    pub module_namespace_: TaggedMember_Union_Cell_Undefined,
    pub deferred_module_namespace_: TaggedMember_Union_Cell_Undefined,
    pub exception_: TaggedMember<Object>,
    pub top_level_capability_: TaggedMember_Union_JSPromise_Undefined,
}

/// A module only ever moves forward through these states (see
/// IsValidTransition, TransitionStatus, and RecordError):
///
///   kUnlinked -> kPreLinking -> kLinking -> kLinked -> kEvaluating
///
///   kPreLinking -> kLinked            (synthetic modules skip kLinking)
///   kPreLinking -> kUnlinked          (failed link resets the graph)
///   kLinking    -> kUnlinked          (failed link resets the graph)
///
///   kEvaluating -> kEvaluatingAsync -> kEvaluated
///   kEvaluating -> kEvaluated
///   kEvaluating -> kEvaluatedError
///   kEvaluatingAsync -> kEvaluatedError
///
/// kEvaluating means the module is on the DFS stack of an in-progress
/// Evaluate() call. kEvaluatedError is the spec's EVALUATED with a non-empty
/// [[EvaluationError]]: {exception} holds the error, or null if a termination
/// exception aborted evaluation. When Evaluate() fails, every module on its
/// DFS stack becomes kEvaluatedError.
///
/// {top_level_capability} is the promise returned by Evaluate(). Evaluate()
/// redirects to the cycle root of an already evaluated strongly connected
/// component, so the capability lives on cycle roots (and on synthetic
/// modules) and mirrors their status: pending while kEvaluating or
/// kEvaluatingAsync, fulfilled when kEvaluated, and rejected with {exception}
/// when kEvaluatedError (dropped to undefined if termination prevented
/// rejecting it, in which case a later Evaluate() materializes a fresh
/// capability rejected with null). These are steady-state invariants:
/// JSPromise resolution runs embedder hooks before the promise changes state,
/// so they are asserted where the capability is used, not in the heap
/// verifier.
pub type Module_Status = i32;
impl Module {
    pub const kFirst: Module_Status = 0;
    /// Order matters!
    pub const kUnlinked: Module_Status = Self::kFirst;
    pub const kPreLinking: Module_Status = Self::kUnlinked + 1;
    pub const kLinking: Module_Status = Self::kPreLinking + 1;
    pub const kLinked: Module_Status = Self::kLinking + 1;
    pub const kEvaluating: Module_Status = Self::kLinked + 1;
    pub const kEvaluatingAsync: Module_Status = Self::kEvaluating + 1;
    pub const kEvaluated: Module_Status = Self::kEvaluatingAsync + 1;
    pub const kEvaluatedError: Module_Status = Self::kEvaluated + 1;
    pub const kLast: Module_Status = Self::kEvaluatedError;

    #[inline]
    pub unsafe fn internal_IsStateIn_Status_121_e5487<const kAllowed0: i32>(s: Module_Status) -> bool { s == kAllowed0 }

    #[inline]
    pub unsafe fn internal_IsStateIn_Status_121_fcf37<
        const kAllowed0: i32,
        const kAllowed1: i32,
        const kAllowed2: i32,
    >(
        s: Module_Status,
    ) -> bool {
        s == kAllowed0 || (s == kAllowed1 || (s == kAllowed2 || (s == 5 || (s == 6 || s == 7))))
    }

    /// Checked state transitions; the allowed edges are statically verified
    /// against IsValidTransition.
    #[inline]
    pub unsafe fn internal_TransitionStatus_T_221_5caa1<const kStates0: i32, const kTo: i32>(
        module: DirectHandle<internal_Module_InState_25c13<SyntheticModule, kStates0>>,
    ) -> DirectHandle<internal_Module_InState_25c13<SyntheticModule, kTo>> {
        rt::check!(
            Self::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self) == kStates0,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self, kTo);
        UncheckedCast_128::<
            internal_Module_InState_25c13<SyntheticModule, kStates0>,
            internal_Module_InState_25c13<SyntheticModule, kTo>,
        >(module)
    }

    #[inline]
    pub unsafe fn internal_TransitionStatus_T_221_8309b<ModuleT: Copy, const kStates0: i32, const kTo: i32>(
        module: Handle<internal_Module_InState_25c13<ModuleT, kStates0>>,
    ) -> Handle<internal_Module_InState_25c13<ModuleT, kTo>> {
        rt::check!(
            Self::status(module.internal_op_arrow_const_e867b().op_arrow() as *const Self) == kStates0,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.internal_op_arrow_const_e867b().op_arrow() as *mut Self, kTo);
        UncheckedCast::<internal_Module_InState_25c13<ModuleT, kStates0>, internal_Module_InState_25c13<ModuleT, kTo>>(
            module,
        )
    }

    /// Transitions from kEvaluating or kEvaluatingAsync to kEvaluatedError.
    /// Records [error] as {exception} (null for a termination exception) and, for
    /// source text modules, drops the generator and ends async evaluation.
    #[inline]
    pub unsafe fn RecordError<ModuleT: Copy, const kStates0: i32>(
        isolate: *mut Isolate,
        module: DirectHandle<internal_Module_InState_25c13<ModuleT, kStates0>>,
        error: DirectHandle<Object>,
    ) -> DirectHandle<internal_Module_InState_25c13<ModuleT, 7>> {
        rt::check!(
            Self::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self) == kStates0,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::RecordErrorInternal(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            isolate,
            error.internal_op_deref_const_1a7e3(),
        );
        UncheckedCast_128::<internal_Module_InState_25c13<ModuleT, kStates0>, internal_Module_InState_25c13<ModuleT, 7>>(
            module,
        )
    }

    #[inline]
    pub unsafe fn IsStateIn_1_2(s: Module_Status) -> bool { s == 1 || s == 2 }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Module_UserResolveCallbacks {
    pub module_callback_bytes: [u8; 8],
    pub source_callback_bytes: [u8; 8],
    pub module_callback_by_index_bytes: [u8; 8],
    pub source_callback_by_index_bytes: [u8; 8],
}

impl Module_UserResolveCallbacks {
    #[inline(always)]
    pub unsafe fn module_callback(
        &self,
    ) -> *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<crate::include::v8_script::Module>> {
        &raw const self.module_callback_bytes
            as *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<crate::include::v8_script::Module>>
    }

    #[inline(always)]
    pub unsafe fn source_callback(
        &self,
    ) -> *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<crate::include::v8_object::Object>> {
        &raw const self.source_callback_bytes
            as *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal<crate::include::v8_object::Object>>
    }

    #[inline(always)]
    pub unsafe fn module_callback_by_index(
        &self,
    ) -> *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<crate::include::v8_script::Module>> {
        &raw const self.module_callback_by_index_bytes
            as *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<crate::include::v8_script::Module>>
    }

    #[inline(always)]
    pub unsafe fn source_callback_by_index(
        &self,
    ) -> *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<crate::include::v8_object::Object>> {
        &raw const self.source_callback_by_index_bytes
            as *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal<crate::include::v8_object::Object>>
    }
}

impl Module_UserResolveCallbacks {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            module_callback_bytes: [0; 8],
            source_callback_bytes: [0; 8],
            module_callback_by_index_bytes: [0; 8],
            source_callback_by_index_bytes: [0; 8],
        };
        *this.module_callback() = None;
        *this.source_callback() = None;
        *this.module_callback_by_index() = None;
        *this.source_callback_by_index() = None;
        this
    }
}

impl Module {
    #[inline]
    pub unsafe fn TransitionStatus_0_DirectHandle_Module_1_2(
        module: DirectHandle<Module_InState_Module_1_2>,
    ) -> DirectHandle_InState_Module_0 {
        rt::check!(
            Self::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self) == 1
                || Self::status(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self) == 2,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self, 0);
        UncheckedCast_128::<Module_InState_Module_1_2, internal_Module_InState_25c13<Self, 0>>(module)
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Module_Overloaded<Ts0, Ts1> {
    pub isolate_bytes: [u8; 8],
    pub _of: std::marker::PhantomData<(Ts0, Ts1)>,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_c2b52 {
    pub isolate_bytes: [u8; 8],
    pub context_bytes: [u8; 8],
    pub callbacks_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_327c1 {
    pub isolate_bytes: [u8; 8],
    pub stack_bytes: [u8; 8],
    pub dfs_index_bytes: [u8; 8],
    pub zone_bytes: [u8; 8],
    pub depth_bytes: [u8; 8],
    pub max_depth_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_Lambda_8da4e {
    pub isolate_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Module_Overloaded_Lambda_Lambda_Lambda_Lambda {
    pub isolate_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
    pub isolate_bytes__: [u8; 8],
    pub debug_event_bytes: [u8; 8],
    pub isolate_bytes___: [u8; 8],
    pub debug_event_bytes_: [u8; 8],
    pub body_threw_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_121bd {
    pub capability_bytes: [u8; 8],
    pub isolate_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_07b02 {
    pub isolate_bytes: [u8; 8],
    pub exception_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_Lambda_80a82 {
    pub isolate_bytes: [u8; 8],
    pub dfs_index_bytes: [u8; 8],
    pub stack_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
    pub body_threw_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_532e2 {
    pub evaluating_module_bytes: [u8; 8],
    pub isolate_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
    pub evaluating_module_bytes_: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_Lambda_3653e {
    pub evaluating_module_bytes: [u8; 8],
    pub isolate_bytes: [u8; 8],
    pub isolate_bytes_: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_Lambda_d9363 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_db16e {
    pub _empty: u8,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_95954 {
    pub isolate_bytes: [u8; 8],
    pub seen_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct Module_Overloaded_Lambda {
    pub isolate_bytes: [u8; 8],
    pub messages_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_352fb {
    pub module_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_a53bf {
    pub exec_list_bytes: [u8; 8],
    pub isolate_bytes: [u8; 8],
    pub worklist_bytes: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Module_InState_25c13<ModuleT, const kStates0: i32> {
    pub base: ModuleT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Module_InState_22b91<ModuleT, const kStates0: i32, const kStates1: i32, const kStates2: i32> {
    pub base: ModuleT,
}

pub type Module_InState_Module_3_6_7 = internal_Module_InState_22b91<Module, 3, 6, 7>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Module_InState_2d25d<const kStates0: i32> {
    pub base: Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Module_InState_909cf<ModuleT, const kStates0: i32, const kStates1: i32> {
    pub base: ModuleT,
}

pub type Module_InState_Module_1_2 = internal_Module_InState_909cf<Module, 1, 2>;

pub type Module_InState_SourceTextModule_4_5 = internal_Module_InState_909cf<SourceTextModule, 4, 5>;

pub type Module_InState_SourceTextModule_5_6 = internal_Module_InState_909cf<SourceTextModule, 5, 6>;

pub type Module_InState_SourceTextModule_5_4_6 = internal_Module_InState_22b91<SourceTextModule, 5, 4, 6>;

pub type Module_InState_SourceTextModule_3_6 = internal_Module_InState_909cf<SourceTextModule, 3, 6>;

pub type Module_InState_SourceTextModule_3_4 = internal_Module_InState_909cf<SourceTextModule, 3, 4>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Module_InState_308b9<ModuleT, const kStates0: i32, const kStates1: i32, const kStates2: i32> {
    pub base: ModuleT,
}

pub type Module_InState_SourceTextModule_2_3_4_5_6_7 = internal_Module_InState_308b9<SourceTextModule, 2, 3, 4>;

pub type Module_InState_SourceTextModule_1_2_3_5_6_7 = internal_Module_InState_308b9<SourceTextModule, 1, 2, 3>;

pub type Module_InState_SourceTextModule_1_2 = internal_Module_InState_909cf<SourceTextModule, 1, 2>;

pub type Module_InState_SyntheticModule_1_2_3_5_6_7 = internal_Module_InState_308b9<SyntheticModule, 1, 2, 3>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits<To> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<To>,
}

pub type CastTraits_InState_SourceTextModule_3 = CastTraits<internal_Module_InState_25c13<SourceTextModule, 3>>;

pub type CastTraits_InState_SourceTextModule_1 = CastTraits<internal_Module_InState_25c13<SourceTextModule, 1>>;

impl<const N: i32> CastTraits<internal_Module_InState_25c13<SourceTextModule, N>> {
    #[inline]
    pub unsafe fn AllowFrom(value: internal_Tagged_c3d49<internal_Module_InState_25c13<Module, N>>) -> bool {
        if !Module::internal_IsStateIn_Status_121_e5487::<N>(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        internal_Is_T_202_4531b::<internal_Module_InState_25c13<Module, N>>(value)
    }
}

impl<const N: i32, const M: i32, const K: i32> CastTraits<internal_Module_InState_308b9<SourceTextModule, N, M, K>> {
    #[inline]
    pub unsafe fn AllowFrom_Tagged_SourceTextModule(value: internal_Tagged_c3d49<SourceTextModule>) -> bool {
        if !Module::internal_IsStateIn_Status_121_fcf37::<N, M, K>(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        true
    }
}

impl CastTraits<Module_InState_SourceTextModule_1_2> {
    #[inline]
    pub unsafe fn AllowFrom_InState_Module_1_2(value: internal_Tagged_c3d49<Module_InState_Module_1_2>) -> bool {
        if !Module::IsStateIn_1_2(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        internal_Is_T_202_4531b::<Module_InState_Module_1_2>(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_e0af(value: internal_Tagged_c3d49<Module_InState_SourceTextModule_1_2_3_5_6_7>) -> bool {
        if !Module::IsStateIn_1_2(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        true
    }
}

impl CastTraits<Module_InState_SyntheticModule_1_2_3_5_6_7> {
    #[inline]
    pub unsafe fn AllowFrom_Module(value: internal_Tagged_c3d49<Module>) -> bool {
        if !Module::internal_IsStateIn_Status_121_fcf37::<1, 2, 3>(Module::status(value.op_arrow())) {
            return false;
        }
        Is_SyntheticModule_Module(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSModuleNamespace {
    pub base: JSSpecialObject,
    pub module_: TaggedMember<Module>,
}

/// In-object fields. These indices represent both the in-object field index,
/// as well as the descriptor index.
pub type JSModuleNamespace_Enum = u32;
impl JSModuleNamespace {
    pub const kToStringTagIndex: JSModuleNamespace_Enum = 0;
    pub const kInObjectFieldCount: JSModuleNamespace_Enum = 1;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kSize: i32 = Self::kHeaderSize + kTaggedSize * Self::kInObjectFieldCount as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDeferredModuleNamespace {
    pub base: JSModuleNamespace,
}

impl JSDeferredModuleNamespace {
    pub const kSize: i32 =
        (size_of::<Self>() as i32).wrapping_add(kTaggedSize * JSModuleNamespace::kInObjectFieldCount as i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptOrModule {
    pub base: Struct,
    pub resource_name_: TaggedMember<Object>,
    pub host_defined_options_: TaggedMember<FixedArray>,
}
