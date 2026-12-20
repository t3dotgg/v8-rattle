// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/module-inl.h, src/objects/module.cc, src/objects/module.h

use crate::include::v8_callbacks::{ModuleImportPhase, module_import_phase};
use crate::include::v8_local_handle::{Local_Context, MaybeLocal_Module, MaybeLocal_Object};
use crate::include::v8_maybe::{
    Just_PropertyAttributes, Just_bool_148, Maybe_PropertyAttributes, Maybe_ShouldThrow, Maybe_bool,
    Nothing_PropertyAttributes, Nothing_bool, kNullMaybe,
};
use crate::include::v8_promise::{Promise, kPromiseHandlerAddedAfterReject};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_Handle_String__ptr_Lambda;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kDontThrow, kTaggedSize, kThrowOnError};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__optional::optional::optional_SuppressDebug;
use crate::src::copies::lib::unordered_set::{unordered_set_2a12, unordered_set_Handle_Module_a8af};
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::handles::handles::{
    DirectHandle_4823, DirectHandle_AccessorInfo, DirectHandle_ArrayList, DirectHandle_Cell, DirectHandle_FixedArray,
    DirectHandle_InState_Module_0, DirectHandle_InState_Module_1_2, DirectHandle_InState_Module_1_3_5_6_7,
    DirectHandle_InState_Module_2, DirectHandle_InState_Module_2_3_5_6_7, DirectHandle_InState_Module_3_6_7,
    DirectHandle_InState_Module_4, DirectHandle_InState_Module_5, DirectHandle_InState_Module_6,
    DirectHandle_InState_Module_7, DirectHandle_InState_SourceTextModule_1, DirectHandle_InState_SourceTextModule_1_2,
    DirectHandle_InState_SourceTextModule_2, DirectHandle_InState_SourceTextModule_3_4,
    DirectHandle_InState_SourceTextModule_3_6, DirectHandle_InState_SourceTextModule_4,
    DirectHandle_InState_SourceTextModule_4_5, DirectHandle_InState_SourceTextModule_5,
    DirectHandle_InState_SourceTextModule_5_4_6, DirectHandle_InState_SourceTextModule_5_6,
    DirectHandle_InState_SourceTextModule_6, DirectHandle_InState_SourceTextModule_7,
    DirectHandle_InState_SyntheticModule_1, DirectHandle_InState_SyntheticModule_3,
    DirectHandle_InState_SyntheticModule_4, DirectHandle_InState_SyntheticModule_6,
    DirectHandle_InState_SyntheticModule_7, DirectHandle_JSAny, DirectHandle_JSDeferredModuleNamespace,
    DirectHandle_JSModuleNamespace, DirectHandle_JSObject, DirectHandle_JSPromise, DirectHandle_JSReceiver,
    DirectHandle_Module, DirectHandle_Name, DirectHandle_Object, DirectHandle_ObjectHashTable,
    DirectHandle_SourceTextModule, DirectHandle_String_, Handle_Cell, Handle_InState_Module_0, Handle_InState_Module_1,
    Handle_InState_Module_3, Handle_InState_SourceTextModule_1, Handle_InState_SourceTextModule_2,
    Handle_InState_SourceTextModule_3, Handle_InState_SourceTextModule_4, Handle_InState_SourceTextModule_5,
    Handle_InState_SourceTextModule_6, Handle_InState_SourceTextModule_7, Handle_InState_SyntheticModule_1,
    Handle_InState_SyntheticModule_3, Handle_Module, Handle_Object, Handle_SourceTextModule, Handle_String_,
    UncheckedCast_1d03, UncheckedCast_1d7e, UncheckedCast_214a, UncheckedCast_2401, UncheckedCast_30ea,
    UncheckedCast_3a25, UncheckedCast_3b3d, UncheckedCast_4194, UncheckedCast_4a44, UncheckedCast_62bd,
    UncheckedCast_69e1, UncheckedCast_7182, UncheckedCast_72dc, UncheckedCast_813b, UncheckedCast_981b,
    UncheckedCast_9829, UncheckedCast_9ff4, UncheckedCast_InState_Module_0_Module, UncheckedCast_InState_Module_0_e434,
    UncheckedCast_InState_Module_1_Module, UncheckedCast_InState_Module_1_d3bc, UncheckedCast_InState_Module_2_Module,
    UncheckedCast_InState_Module_3_Module, UncheckedCast_InState_Module_4_Module,
    UncheckedCast_InState_Module_5_Module, UncheckedCast_InState_Module_6_Module,
    UncheckedCast_InState_Module_7_Module, UncheckedCast_a126, UncheckedCast_aa22, UncheckedCast_b186,
    UncheckedCast_bcb9, UncheckedCast_c846, direct_handle_JSModuleNamespace, direct_handle_Object, handle_Cell,
    handle_Module, handle_SourceTextModule, handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSPromise, MaybeDirectHandle_Object, MaybeHandle_Cell, MaybeHandle_SourceTextModule,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{
    Cast_178d, Cast_37b3, Cast_Cell_Object_DirectHandle, Cast_Cell_Object_Tagged,
    Cast_Cell_Union_Cell_Undefined_Tagged, Cast_FixedArray_Object_Tagged, Cast_JSModuleNamespace_Object_Tagged,
    Cast_JSPromise_9add, Cast_SourceTextModule_Module, Cast_SourceTextModule_Module_Tagged,
    Cast_SourceTextModule_Object_Tagged, Cast_SourceTextModule_a65e, Cast_String__Name_DirectHandle,
    Cast_String__Object_Tagged, Cast_SyntheticModule_a7eb, CheckedCast_299e, CheckedCast_888e,
    CheckedCast_SourceTextModule_518b, CheckedCast_c05c, Is_SourceTextModule, Is_SourceTextModule_70d9,
    Is_SourceTextModule_ad1a, Is_SourceTextModule_d7d5, Is_SyntheticModule_Module, TryCast_2bb9, TryCast_3a6c,
    TryCast_Module_Object_Handle, TryCast_SourceTextModule_61f1, TryCast_SourceTextModule_Module_Handle,
    TryCast_SourceTextModule_Module_Tagged, TryCast_cbd9,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::fixed_array::{
    ArrayList, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    HashTableBase, HashTable_ObjectHashTable_132a, ObjectHashTableBase_ObjectHashTable_cadf,
};
use crate::src::objects::heap_object::{
    HeapObject, IsJSDeferredModuleNamespace_Tagged_HeapObject, IsJSModuleNamespace, IsJSPromise_Tagged_HeapObject,
    IsJSReceiver, IsSourceTextModule, IsSourceTextModule_Tagged_HeapObject, IsSymbol, IsSymbol_Tagged_HeapObject,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_objects::{JSObject, JSReceiver, JSSpecialObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{
    CLEAR_INOBJECT_PROPERTIES, GetShouldThrow, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode, comparison_result,
};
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
use crate::src::objects::string::String_;
use crate::src::objects::struct_::Struct;
use crate::src::objects::synthetic_module::SyntheticModule;
use crate::src::objects::tagged::{
    Tagged_0862, Tagged_0e25, Tagged_FixedArray, Tagged_InState_Module_1, Tagged_InState_Module_1_2,
    Tagged_InState_Module_3, Tagged_Module, Tagged_Object, Tagged_ObjectHashTable, Tagged_SourceTextModule,
    Tagged_SourceTextModuleInfo, Tagged_Union_Cell_Undefined, Tagged_Union_JSPromise_Undefined, Tagged_d7e1,
};
use crate::src::objects::tagged_field::{
    TaggedMember_FixedArray, TaggedMember_Module, TaggedMember_Object, TaggedMember_ObjectHashTable, TaggedMember_Smi,
    TaggedMember_Union_Cell_Undefined, TaggedMember_Union_JSPromise_Undefined,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator_Handle_Module;
use crate::src::zone::zone_containers::{
    ZoneForwardList_4c22, ZoneUnorderedSet_Tagged_SourceTextModule_Hash, ZoneVector_Handle_String_,
    ZoneVector_Tagged_SourceTextModule,
};

impl ScriptOrModule {
    #[inline]
    pub unsafe fn resource_name(this: *const Self) -> Tagged_Object { (*this).resource_name_.load() }

    #[inline]
    pub unsafe fn host_defined_options(this: *const Self) -> Tagged_FixedArray { (*this).host_defined_options_.load() }
}

impl SourceTextModule {
    #[inline]
    pub unsafe fn has_toplevel_await(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn set_has_toplevel_await(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_0_1(value));
    }

    #[inline]
    pub unsafe fn async_evaluation_ordinal(this: *const Self) -> u32 { Self::flags(this).base.get_BitField_u32_1_30() }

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
        let value: ModuleImportPhase = Self::flags(this).phase();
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
    pub unsafe fn call(self, module: Tagged_Module) -> usize { Module::hash(module.op_arrow()) as usize }
}

impl SourceTextModule {
    #[inline]
    pub unsafe fn info(this: *const Self) -> Tagged_SourceTextModuleInfo {
        ScopeInfo::ModuleDescriptorInfo(
            SharedFunctionInfo::scope_info(Self::GetSharedFunctionInfo(this).op_arrow()).op_arrow(),
        )
    }
}

impl SourceTextModuleInfo {
    #[inline]
    pub unsafe fn module_requests(this: *const Self) -> Tagged_FixedArray {
        Cast_FixedArray_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::kModuleRequestsIndex),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn special_exports(this: *const Self) -> Tagged_FixedArray {
        Cast_FixedArray_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::kSpecialExportsIndex),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regular_exports(this: *const Self) -> Tagged_FixedArray {
        Cast_FixedArray_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::kRegularExportsIndex),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn regular_imports(this: *const Self) -> Tagged_FixedArray {
        Cast_FixedArray_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::kRegularImportsIndex),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn namespace_imports(this: *const Self) -> Tagged_FixedArray {
        Cast_FixedArray_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::kNamespaceImportsIndex),
            SourceLocation::CurrentIfDebug(),
        )
    }

    // TODO(crbug.com/401059828): make it DEBUG only, once investigation is over.
    #[inline]
    pub unsafe fn Equals(this: *const Self, other: Tagged_SourceTextModuleInfo) -> bool {
        Self::regular_exports(this).base.base.op_eq_1_usize(Self::regular_exports(other.op_arrow()).base.base)
            && Self::regular_imports(this).base.base.op_eq_1_usize(Self::regular_imports(other.op_arrow()).base.base)
            && Self::special_exports(this).base.base.op_eq_1_usize(Self::special_exports(other.op_arrow()).base.base)
            && Self::namespace_imports(this)
                .base
                .base
                .op_eq_1_usize(Self::namespace_imports(other.op_arrow()).base.base)
            && Self::module_requests(this).base.base.op_eq_1_usize(Self::module_requests(other.op_arrow()).base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleHandleHash {
    pub _empty: u8,
}

impl ModuleHandleHash {
    #[inline(always)]
    pub unsafe fn call(self, module: DirectHandle_Module) -> usize {
        Module::hash(module.op_arrow().op_arrow().op_arrow()) as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleHandleEqual {
    pub _empty: u8,
}

impl ModuleHandleEqual {
    #[inline(always)]
    pub unsafe fn call(self, lhs: DirectHandle_Module, rhs: DirectHandle_Module) -> bool {
        lhs.op_deref().base.base.op_eq_1_usize(rhs.op_deref().base.base)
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
        unordered_set_Handle_Module_a8af::dtor(this as *mut unordered_set_Handle_Module_a8af);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        unordered_set_Handle_Module_a8af::ctor(
            this as *mut unordered_set_Handle_Module_a8af,
            2,
            &rt::zeroed!(ModuleHandleHash),
            &rt::zeroed!(ModuleHandleEqual),
            &ZoneAllocator_Handle_Module::new(zone),
        );
    }
}

impl Module {
    #[inline]
    pub unsafe fn MatchState_DirectHandle_de1a(
        module: DirectHandle_SourceTextModule,
        handlers: *mut SourceTextModule_AsyncModuleExecutionRejected_Lambda_1210,
        handlers_3: *mut SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216,
    ) {
        let kHandledMask: u32 = 160;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_07b02 = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_07b02);
            *(v_1 as *mut SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216::call(
                    &raw mut overloaded as *const SourceTextModule_AsyncModuleExecutionRejected_Lambda_1216,
                    UncheckedCast_72dc(module),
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
        module: DirectHandle_SourceTextModule,
        handlers: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531,
        handlers_3: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544,
        handlers_4: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548,
    ) -> bool {
        let kHandledMask: u32 = 224;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_Lambda_3653e = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_Lambda_3653e);
            *(v_1 as *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1531) = *handlers;
            *((v_1 as *mut u8).add(16)
                as *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548) = *handlers_4;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow().op_arrow() as *const Self);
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
                    UncheckedCast_72dc(module),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544::call(
                    &raw mut overloaded
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1544,
                    UncheckedCast_9829(module),
                );
            }
            Self::kEvaluatedError => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548::call(
                    (&raw mut overloaded as *mut u8).add(16)
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_call_Lambda_1548,
                    UncheckedCast_c846(module),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_DirectHandle_85e5(
        module: DirectHandle_SourceTextModule,
        handlers: *mut SourceTextModule_IsModuleSCCEvaluated_Lambda_1609,
        handlers_3: *mut SourceTextModule_IsModuleSCCEvaluated_Lambda_1610,
        handlers_4: *mut SourceTextModule_IsModuleSCCEvaluated_Lambda_1615,
    ) -> bool {
        let kHandledMask: u32 = 248;
        let mut overloaded = internal_Module_Overloaded_Lambda_Lambda_Lambda_d9363 { _empty: 0 };
        let status = Self::status(module.op_arrow().op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => return SourceTextModule_IsModuleSCCEvaluated_Lambda_1609::call(&raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1609, DirectHandle_InState_SourceTextModule_3_4::new_InState_SourceTextModule_3(UncheckedCast_30ea(module))),
            Self::kEvaluating => return SourceTextModule_IsModuleSCCEvaluated_Lambda_1609::call(&raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1609, DirectHandle_InState_SourceTextModule_3_4::new_InState_SourceTextModule_4(UncheckedCast_981b(module))),
            Self::kEvaluatingAsync => return SourceTextModule_IsModuleSCCEvaluated_Lambda_1610::call(&raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1610, DirectHandle_InState_SourceTextModule_5_6::new_InState_SourceTextModule_5_DirectHandle_InState_SourceTextModule_5(UncheckedCast_72dc(module))),
            Self::kEvaluated => return SourceTextModule_IsModuleSCCEvaluated_Lambda_1610::call(&raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1610, DirectHandle_InState_SourceTextModule_5_6::new_InState_SourceTextModule_6_DirectHandle_InState_SourceTextModule_6(UncheckedCast_9829(module))),
            Self::kEvaluatedError => return SourceTextModule_IsModuleSCCEvaluated_Lambda_1615::call(&raw mut overloaded as *const SourceTextModule_IsModuleSCCEvaluated_Lambda_1615, UncheckedCast_c846(module)),
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_DirectHandle_e53f(
        module: DirectHandle_SourceTextModule,
        handlers: *mut SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda,
    ) {
        let kHandledMask: u32 = 32;
        let mut overloaded: Module_Overloaded_Lambda = {
            rt::large!(v_1, Module_Overloaded_Lambda);
            *(v_1 as *mut SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda) = *handlers;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda::call(
                    &raw mut overloaded as *const SourceTextModule_GetStalledTopLevelAwaitMessages_Lambda,
                    UncheckedCast_72dc(module),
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
        module: Handle_Module,
        handlers: *mut Module_ResetGraph_Lambda_146,
        handlers_3: *mut Module_ResetGraph_Lambda_155,
    ) {
        let kHandledMask: u32 = 239;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_956db = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_956db);
            *(v_1 as *mut Module_ResetGraph_Lambda_155) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow());
        match status {
            Self::kUnlinked => return,
            Self::kPreLinking => {
                Module_ResetGraph_Lambda_155::call(
                    &raw mut overloaded as *const Module_ResetGraph_Lambda_155,
                    DirectHandle_InState_Module_1_2::new_InState_Module_1(UncheckedCast_InState_Module_1_Module(
                        module,
                    )),
                );
                return;
            }
            Self::kLinking => {
                Module_ResetGraph_Lambda_155::call(
                    &raw mut overloaded as *const Module_ResetGraph_Lambda_155,
                    DirectHandle_InState_Module_1_2::new_InState_Module_2(UncheckedCast_InState_Module_2_Module(
                        module,
                    )),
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
        module: Handle_Module,
        handlers: *mut Module_PrepareInstantiate_Lambda_270,
        handlers_3: *mut Module_PrepareInstantiate_Lambda_272,
    ) -> bool {
        let kHandledMask: u32 = 235;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_c2b52 = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_c2b52);
            *(v_1 as *mut Module_PrepareInstantiate_Lambda_272) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow());
        match status {
            Self::kUnlinked => {
                return Module_PrepareInstantiate_Lambda_272::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_272,
                    UncheckedCast_InState_Module_0_Module(module),
                );
            }
            Self::kPreLinking => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle_InState_Module_1_3_5_6_7::new_InState_Module_1(UncheckedCast_InState_Module_1_Module(
                        module,
                    )),
                );
            }
            Self::kLinking => {}
            Self::kLinked => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle_InState_Module_1_3_5_6_7::new_InState_Module_3(UncheckedCast_InState_Module_3_Module(
                        module,
                    )),
                );
            }
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle_InState_Module_1_3_5_6_7::new_InState_Module_5(UncheckedCast_InState_Module_5_Module(
                        module,
                    )),
                );
            }
            Self::kEvaluated => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle_InState_Module_1_3_5_6_7::new_InState_Module_6(UncheckedCast_InState_Module_6_Module(
                        module,
                    )),
                );
            }
            Self::kEvaluatedError => {
                return Module_PrepareInstantiate_Lambda_270::call(
                    &raw mut overloaded as *const Module_PrepareInstantiate_Lambda_270,
                    DirectHandle_InState_Module_1_3_5_6_7::new_InState_Module_7(UncheckedCast_InState_Module_7_Module(
                        module,
                    )),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_e9db5(
        module: Handle_Module,
        handlers: *mut Module_FinishInstantiate_Lambda_295,
        handlers_3: *mut Module_FinishInstantiate_Lambda_297,
    ) -> bool {
        let kHandledMask: u32 = 238;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_327c1 = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_327c1);
            *(v_1 as *mut Module_FinishInstantiate_Lambda_297) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow());
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {
                return Module_FinishInstantiate_Lambda_297::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_297,
                    UncheckedCast_InState_Module_1_Module(module),
                );
            }
            Self::kLinking => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle_InState_Module_2_3_5_6_7::new_InState_Module_2(UncheckedCast_InState_Module_2_Module(
                        module,
                    )),
                );
            }
            Self::kLinked => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle_InState_Module_2_3_5_6_7::new_InState_Module_3(UncheckedCast_InState_Module_3_Module(
                        module,
                    )),
                );
            }
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle_InState_Module_2_3_5_6_7::new_InState_Module_5(UncheckedCast_InState_Module_5_Module(
                        module,
                    )),
                );
            }
            Self::kEvaluated => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle_InState_Module_2_3_5_6_7::new_InState_Module_6(UncheckedCast_InState_Module_6_Module(
                        module,
                    )),
                );
            }
            Self::kEvaluatedError => {
                return Module_FinishInstantiate_Lambda_295::call(
                    &raw mut overloaded as *const Module_FinishInstantiate_Lambda_295,
                    DirectHandle_InState_Module_2_3_5_6_7::new_InState_Module_7(UncheckedCast_InState_Module_7_Module(
                        module,
                    )),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_Module_4d4c(
        module: Handle_Module,
        handlers: *mut Module_Evaluate_Lambda_386,
        handlers_3: *mut Module_Evaluate_Lambda_396,
        handlers_4: *mut Module_Evaluate_Lambda_414,
        handlers_5: *mut Module_Evaluate_Lambda_433,
    ) -> MaybeDirectHandle_JSPromise {
        let kHandledMask: u32 = 232;
        let mut overloaded: Module_Overloaded_Lambda_Lambda_Lambda_Lambda = {
            rt::large!(v_1, Module_Overloaded_Lambda_Lambda_Lambda_Lambda);
            *(v_1 as *mut Module_Evaluate_Lambda_386) = *handlers;
            *((v_1 as *mut u8).add(8) as *mut Module_Evaluate_Lambda_396) = *handlers_3;
            *((v_1 as *mut u8).add(16) as *mut Module_Evaluate_Lambda_414) = *handlers_4;
            *((v_1 as *mut u8).add(32) as *mut Module_Evaluate_Lambda_433) = *handlers_5;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow());
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return Module_Evaluate_Lambda_433::call(
                    (&raw mut overloaded as *mut u8).add(32) as *const Module_Evaluate_Lambda_433,
                    UncheckedCast_InState_Module_3_Module(module),
                );
            }
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return Module_Evaluate_Lambda_386::call(
                    &raw mut overloaded as *const Module_Evaluate_Lambda_386,
                    DirectHandle_InState_Module_5::new_InState_Module_5(UncheckedCast_InState_Module_5_Module(module)),
                );
            }
            Self::kEvaluated => {
                return Module_Evaluate_Lambda_396::call(
                    (&raw mut overloaded as *mut u8).add(8) as *const Module_Evaluate_Lambda_396,
                    DirectHandle_InState_Module_6::new_InState_Module_6(UncheckedCast_InState_Module_6_Module(module)),
                );
            }
            Self::kEvaluatedError => {
                return Module_Evaluate_Lambda_414::call(
                    (&raw mut overloaded as *mut u8).add(16) as *const Module_Evaluate_Lambda_414,
                    DirectHandle_InState_Module_7::new_InState_Module_7(UncheckedCast_InState_Module_7_Module(module)),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_57b66(
        module: Handle_Module,
        handlers: *mut SourceTextModule_ReadyForSyncExecution_Lambda_1677,
        handlers_3: *mut SourceTextModule_ReadyForSyncExecution_Lambda_1681,
    ) -> bool {
        let kHandledMask: u32 = 216;
        let mut overloaded = internal_Module_Overloaded_Lambda_Lambda_db16e { _empty: 0 };
        let status = Self::status(module.op_arrow().op_arrow());
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1677::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1677,
                    DirectHandle_InState_Module_3_6_7::new_InState_Module_3(UncheckedCast_InState_Module_3_Module(
                        module,
                    )),
                );
            }
            Self::kEvaluating => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1681::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1681,
                    DirectHandle_InState_Module_4::new_InState_Module_4(UncheckedCast_InState_Module_4_Module(module)),
                );
            }
            Self::kEvaluatingAsync => {}
            Self::kEvaluated => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1677::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1677,
                    DirectHandle_InState_Module_3_6_7::new_InState_Module_6(UncheckedCast_InState_Module_6_Module(
                        module,
                    )),
                );
            }
            Self::kEvaluatedError => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1677::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1677,
                    DirectHandle_InState_Module_3_6_7::new_InState_Module_7(UncheckedCast_InState_Module_7_Module(
                        module,
                    )),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn internal_MatchState_Handle_Module_Lambda_Lambda_Handle_Module_Lambda_ref_Lambda_ref_126_0f9e8(
        module: Handle_Module,
        handlers: *mut SourceTextModule_FinishInstantiate_Lambda_737,
        handlers_3: *mut SourceTextModule_FinishInstantiate_Lambda_742,
    ) {
        let kHandledMask: u32 = 236;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_352fb = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_352fb);
            *(v_1 as *mut SourceTextModule_FinishInstantiate_Lambda_737) = *handlers;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow());
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {
                SourceTextModule_FinishInstantiate_Lambda_737::call(
                    &raw mut overloaded as *const SourceTextModule_FinishInstantiate_Lambda_737,
                    DirectHandle_InState_Module_2::new_InState_Module_2(UncheckedCast_InState_Module_2_Module(module)),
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
        module: Handle_SourceTextModule,
        handlers: *mut Module_Evaluate_Lambda_330,
        handlers_3: *mut Module_Evaluate_Lambda_334,
        handlers_4: *mut Module_Evaluate_Lambda_341,
    ) -> Handle_Module {
        let kHandledMask: u32 = 232;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_Lambda_8da4e = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_Lambda_8da4e);
            *(v_1 as *mut Module_Evaluate_Lambda_334) = *handlers_3;
            *((v_1 as *mut u8).add(8) as *mut Module_Evaluate_Lambda_341) = *handlers_4;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return Module_Evaluate_Lambda_330::call(
                    &raw mut overloaded as *const Module_Evaluate_Lambda_330,
                    UncheckedCast_69e1(module),
                );
            }
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return Module_Evaluate_Lambda_334::call(
                    &raw mut overloaded as *const Module_Evaluate_Lambda_334,
                    DirectHandle_InState_SourceTextModule_5_6::new_InState_SourceTextModule_5(UncheckedCast_62bd(
                        module,
                    )),
                );
            }
            Self::kEvaluated => {
                return Module_Evaluate_Lambda_334::call(
                    &raw mut overloaded as *const Module_Evaluate_Lambda_334,
                    DirectHandle_InState_SourceTextModule_5_6::new_InState_SourceTextModule_6(UncheckedCast_b186(
                        module,
                    )),
                );
            }
            Self::kEvaluatedError => {
                return Module_Evaluate_Lambda_341::call(
                    (&raw mut overloaded as *mut u8).add(8) as *const Module_Evaluate_Lambda_341,
                    UncheckedCast_7182(module),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_68c6(
        module: Handle_SourceTextModule,
        handlers: *mut SourceTextModule_Evaluate_Lambda_1088,
        handlers_3: *mut SourceTextModule_Evaluate_Lambda_1092,
    ) -> bool {
        let kHandledMask: u32 = 96;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_121bd = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_121bd);
            *(v_1 as *mut SourceTextModule_Evaluate_Lambda_1092) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return SourceTextModule_Evaluate_Lambda_1088::call(
                    &raw mut overloaded as *const SourceTextModule_Evaluate_Lambda_1088,
                    DirectHandle_InState_SourceTextModule_5::new_InState_SourceTextModule_5(UncheckedCast_62bd(module)),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_Evaluate_Lambda_1092::call(
                    &raw mut overloaded as *const SourceTextModule_Evaluate_Lambda_1092,
                    DirectHandle_InState_SourceTextModule_6::new_InState_SourceTextModule_6(UncheckedCast_b186(module)),
                );
            }
            Self::kEvaluatedError => {}
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_320e(
        module: Handle_SourceTextModule,
        handlers: *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121,
        handlers_3: *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128,
    ) -> Maybe_bool {
        let kHandledMask: u32 = 160;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_35650 = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_35650);
            *(v_1 as *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                return SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128::call(
                    &raw mut overloaded as *const SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1128,
                    UncheckedCast_62bd(module),
                );
            }
            Self::kEvaluated => {}
            Self::kEvaluatedError => {
                return SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121::call(
                    &raw mut overloaded as *const SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_1121,
                    DirectHandle_InState_SourceTextModule_7::new_InState_SourceTextModule_7(UncheckedCast_7182(module)),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_51fe(
        module: Handle_SourceTextModule,
        handlers: *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1163,
        handlers_3: *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168,
    ) {
        let kHandledMask: u32 = 160;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_e3428 = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_e3428);
            *(v_1 as *mut SourceTextModule_AsyncModuleExecutionFulfilled_Lambda_call_Lambda_1168) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow() as *const Self);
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
                    UncheckedCast_62bd(module),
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
        module: Handle_SourceTextModule,
        handlers: *mut SourceTextModule_InnerModuleEvaluation_Lambda_1393,
        handlers_3: *mut SourceTextModule_InnerModuleEvaluation_Lambda_1399,
        handlers_4: *mut SourceTextModule_InnerModuleEvaluation_Lambda_1404,
    ) -> bool {
        let kHandledMask: u32 = 248;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_Lambda_80a82 = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_Lambda_80a82);
            *(v_1 as *mut SourceTextModule_InnerModuleEvaluation_Lambda_1399) = *handlers_3;
            *((v_1 as *mut u8).add(8) as *mut SourceTextModule_InnerModuleEvaluation_Lambda_1404) = *handlers_4;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1404::call(
                    (&raw mut overloaded as *mut u8).add(8)
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_1404,
                    UncheckedCast_69e1(module),
                );
            }
            Self::kEvaluating => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1393::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_1393,
                    DirectHandle_InState_SourceTextModule_5_4_6::new_InState_SourceTextModule_4(UncheckedCast_3a25(
                        module,
                    )),
                );
            }
            Self::kEvaluatingAsync => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1393::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_1393,
                    DirectHandle_InState_SourceTextModule_5_4_6::new_InState_SourceTextModule_5(UncheckedCast_62bd(
                        module,
                    )),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1393::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_1393,
                    DirectHandle_InState_SourceTextModule_5_4_6::new_InState_SourceTextModule_6(UncheckedCast_b186(
                        module,
                    )),
                );
            }
            Self::kEvaluatedError => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_1399::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_1399,
                    DirectHandle_InState_SourceTextModule_7::new_InState_SourceTextModule_7(UncheckedCast_7182(module)),
                );
            }
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_13a3(
        module: Handle_SourceTextModule,
        handlers: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498,
        handlers_3: *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516,
    ) -> bool {
        let kHandledMask: u32 = 112;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_532e2 = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_532e2);
            *(v_1 as *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498) = *handlers;
            *((v_1 as *mut u8).add(16) as *mut SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516) =
                *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498::call(
                    &raw mut overloaded as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1498,
                    DirectHandle_InState_SourceTextModule_4::new_InState_SourceTextModule_4(UncheckedCast_3a25(module)),
                );
            }
            Self::kEvaluatingAsync => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516::call(
                    (&raw mut overloaded as *mut u8).add(16)
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516,
                    DirectHandle_InState_SourceTextModule_5_6::new_InState_SourceTextModule_5(UncheckedCast_62bd(
                        module,
                    )),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516::call(
                    (&raw mut overloaded as *mut u8).add(16)
                        as *const SourceTextModule_InnerModuleEvaluation_Lambda_call_Lambda_1516,
                    DirectHandle_InState_SourceTextModule_5_6::new_InState_SourceTextModule_6(UncheckedCast_b186(
                        module,
                    )),
                );
            }
            Self::kEvaluatedError => {}
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_a0f9(
        module: Handle_SourceTextModule,
        handlers: *mut SourceTextModule_ReadyForSyncExecution_Lambda_1693,
        handlers_3: *mut SourceTextModule_ReadyForSyncExecution_Lambda_1696,
    ) -> bool {
        let kHandledMask: u32 = 120;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_95954 = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_95954);
            *(v_1 as *mut SourceTextModule_ReadyForSyncExecution_Lambda_1696) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1696::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1696,
                    DirectHandle_InState_SourceTextModule_3_6::new_InState_SourceTextModule_3(UncheckedCast_69e1(
                        module,
                    )),
                );
            }
            Self::kEvaluating => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1693::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1693,
                    DirectHandle_InState_SourceTextModule_4_5::new_InState_SourceTextModule_4(UncheckedCast_3a25(
                        module,
                    )),
                );
            }
            Self::kEvaluatingAsync => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1693::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1693,
                    DirectHandle_InState_SourceTextModule_4_5::new_InState_SourceTextModule_5(UncheckedCast_62bd(
                        module,
                    )),
                );
            }
            Self::kEvaluated => {
                return SourceTextModule_ReadyForSyncExecution_Lambda_1696::call(
                    &raw mut overloaded as *const SourceTextModule_ReadyForSyncExecution_Lambda_1696,
                    DirectHandle_InState_SourceTextModule_3_6::new_InState_SourceTextModule_6(UncheckedCast_b186(
                        module,
                    )),
                );
            }
            Self::kEvaluatedError => {}
            _ => {}
        }
        Self::FatalUnexpectedStatus(status, kHandledMask)
    }

    #[inline]
    pub unsafe fn MatchState_Handle_6816(
        module: Handle_SourceTextModule,
        handlers: *mut SourceTextModule_GatherAvailableAncestors_Lambda_909,
        handlers_3: *mut SourceTextModule_GatherAvailableAncestors_Lambda_910,
    ) {
        let kHandledMask: u32 = 160;
        let mut overloaded: internal_Module_Overloaded_Lambda_Lambda_a53bf = {
            rt::large!(v_1, internal_Module_Overloaded_Lambda_Lambda_a53bf);
            *(v_1 as *mut SourceTextModule_GatherAvailableAncestors_Lambda_910) = *handlers_3;
            *v_1
        };
        let status = Self::status(module.op_arrow().op_arrow() as *const Self);
        match status {
            Self::kUnlinked => {}
            Self::kPreLinking => {}
            Self::kLinking => {}
            Self::kLinked => {}
            Self::kEvaluating => {}
            Self::kEvaluatingAsync => {
                SourceTextModule_GatherAvailableAncestors_Lambda_910::call(
                    &raw mut overloaded as *const SourceTextModule_GatherAvailableAncestors_Lambda_910,
                    UncheckedCast_62bd(module),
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

impl Module_InState_Module_1_2 {
    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: Tagged_ObjectHashTable, mode: WriteBarrierMode) {
        Module::set_exports(this as *mut Module, value, mode);
    }
}

impl Module_InState_SourceTextModule_1_2 {
    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: Tagged_ObjectHashTable, mode: WriteBarrierMode) {
        Module::set_exports(this as *mut Module, value, mode);
    }
}

impl Module_InState_SourceTextModule_1 {
    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: Tagged_ObjectHashTable, mode: WriteBarrierMode) {
        Module::set_exports(this as *mut Module, value, mode);
    }
}

impl Module_InState_SyntheticModule_1 {
    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: Tagged_ObjectHashTable, mode: WriteBarrierMode) {
        Module::set_exports(&raw mut (*this).base.base, value, mode);
    }
}

impl Module_InState_SourceTextModule_2_3_4_5_6_7 {
    #[inline]
    pub unsafe fn set_star_exports(this: *mut Self, value: Tagged_ObjectHashTable, mode: WriteBarrierMode) {
        Module::set_exports(this as *mut Module, value, mode);
    }

    #[inline]
    pub unsafe fn ExportsFinalized(this: *const Self) -> bool { Module::ExportsFinalized(this as *const Module) }
}

impl Module_InState_SourceTextModule_5_6 {
    #[inline]
    pub unsafe fn GetCycleRoot(this: *const Self) -> Tagged_SourceTextModule {
        CheckedCast_SourceTextModule_518b(
            SourceTextModule::cycle_root(this as *const SourceTextModule),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl Module_InState_SourceTextModule_5 {
    #[inline]
    pub unsafe fn GetCycleRoot(this: *const Self) -> Tagged_SourceTextModule {
        CheckedCast_SourceTextModule_518b(
            SourceTextModule::cycle_root(this as *const SourceTextModule),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl Module_InState_SourceTextModule_5_6 {
    #[inline]
    pub unsafe fn GetCycleRoot_Isolate_ptr(this: *const Self, isolate: *mut Isolate) -> Handle_SourceTextModule {
        handle_SourceTextModule(Self::GetCycleRoot(this), isolate)
    }
}

impl Module_InState_SourceTextModule_5 {
    #[inline]
    pub unsafe fn GetCycleRoot_Isolate_ptr(this: *const Self, isolate: *mut Isolate) -> Handle_SourceTextModule {
        handle_SourceTextModule(Self::GetCycleRoot(this), isolate)
    }
}

impl Module_InState_SourceTextModule_7 {
    #[inline]
    pub unsafe fn TryGetCycleRoot(this: *const Self, isolate: *mut Isolate) -> MaybeHandle_SourceTextModule {
        let root = SourceTextModule::cycle_root(this as *const SourceTextModule);
        if IsTheHole_Tagged_HeapObject(root.base) {
            return MaybeHandle_SourceTextModule::new();
        }
        MaybeHandle_SourceTextModule::new_SourceTextModule(handle_SourceTextModule(
            Cast_SourceTextModule_a65e(root, SourceLocation::CurrentIfDebug()),
            isolate,
        ))
    }
}

impl Module_InState_SourceTextModule_4 {
    #[inline]
    pub unsafe fn dfs_index(this: *const Self) -> i32 { SourceTextModule::dfs_index(this as *const SourceTextModule) }
}

impl Module_InState_SourceTextModule_2 {
    #[inline]
    pub unsafe fn dfs_index(this: *const Self) -> i32 { SourceTextModule::dfs_index(this as *const SourceTextModule) }
}

impl Module_InState_SourceTextModule_4 {
    #[inline]
    pub unsafe fn dfs_ancestor_index(this: *const Self) -> i32 {
        SourceTextModule::dfs_ancestor_index(this as *const SourceTextModule)
    }
}

impl Module_InState_SourceTextModule_2 {
    #[inline]
    pub unsafe fn dfs_ancestor_index(this: *const Self) -> i32 {
        SourceTextModule::dfs_ancestor_index(this as *const SourceTextModule)
    }

    #[inline]
    pub unsafe fn UpdateDfsAncestorIndex(this: *mut Self, child: DirectHandle_InState_SourceTextModule_2) {
        SourceTextModule::set_dfs_ancestor_index(
            this as *mut SourceTextModule,
            Self::dfs_ancestor_index(this).min(Self::dfs_ancestor_index(child.op_arrow().op_arrow().op_arrow())),
        );
    }
}

impl Module_InState_SourceTextModule_4 {
    #[inline]
    pub unsafe fn UpdateDfsAncestorIndex(this: *mut Self, child: DirectHandle_InState_SourceTextModule_4) {
        SourceTextModule::set_dfs_ancestor_index(
            this as *mut SourceTextModule,
            Self::dfs_ancestor_index(this).min(Self::dfs_ancestor_index(child.op_arrow().op_arrow().op_arrow())),
        );
    }

    #[inline]
    pub unsafe fn HasPendingAsyncDependencies(this: *mut Self) -> bool {
        SourceTextModule::HasPendingAsyncDependencies(this as *mut SourceTextModule)
    }
}

impl Module_InState_SourceTextModule_5 {
    #[inline]
    pub unsafe fn HasPendingAsyncDependencies(this: *mut Self) -> bool {
        SourceTextModule::HasPendingAsyncDependencies(this as *mut SourceTextModule)
    }
}

impl Module_InState_SourceTextModule_4 {
    #[inline]
    pub unsafe fn IncrementPendingAsyncDependencies(this: *mut Self) {
        SourceTextModule::IncrementPendingAsyncDependencies(this as *mut SourceTextModule);
    }
}

impl Module_InState_SourceTextModule_5 {
    #[inline]
    pub unsafe fn DecrementPendingAsyncDependencies(this: *mut Self) {
        SourceTextModule::DecrementPendingAsyncDependencies(this as *mut SourceTextModule);
    }
}

impl SourceTextModule {
    #[inline]
    pub unsafe fn AddAsyncParentModule(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_4_5,
        parent: DirectHandle_InState_SourceTextModule_4,
    ) {
        let async_parent_modules = DirectHandle_ArrayList::new_Tagged_ArrayList(
            Self::async_parent_modules(module.op_arrow().op_arrow().op_arrow() as *const Self),
            isolate,
        );
        let new_array_list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            isolate,
            async_parent_modules,
            DirectHandle_Object::new_InState_SourceTextModule_4(parent),
            allocation_type::kYoung,
        );
        Self::set_async_parent_modules(
            module.op_arrow().op_arrow().op_arrow() as *mut Self,
            new_array_list.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetAsyncParentModule(this: *mut Self, isolate: *mut Isolate, index: u32) -> Handle_SourceTextModule {
        let module = Handle_SourceTextModule::new_Tagged_SourceTextModule(
            Cast_SourceTextModule_Object_Tagged(
                TaggedArrayBase_ArrayList_Object_HeapObject::get(
                    Self::async_parent_modules(this).op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        module
    }

    #[inline]
    pub unsafe fn AsyncParentModuleCount(this: *mut Self) -> u32 {
        *SafeHeapObjectSize::base_value_a903e(&mut ArrayList::ulength(Self::async_parent_modules(this).op_arrow()))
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
    pub unsafe fn exports(this: *const Self) -> Tagged_ObjectHashTable { (*this).exports_.load() }

    #[inline]
    pub unsafe fn set_exports(this: *mut Self, value: Tagged_ObjectHashTable, mode: WriteBarrierMode) {
        rt::check!(!Self::ExportsFinalized(this), V8_Fatal, c"!ExportsFinalized()");
        TaggedMember_ObjectHashTable::store(&raw mut (*this).exports_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> i32 { (*this).hash_.load().value() }

    #[inline]
    pub unsafe fn set_hash(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).hash_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn status(this: *const Self) -> Module_Status { (*this).status_.load().value() }

    #[inline]
    pub unsafe fn set_status(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).status_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn module_namespace(this: *const Self) -> Tagged_Union_Cell_Undefined {
        (*this).module_namespace_.load()
    }

    #[inline]
    pub unsafe fn set_module_namespace(this: *mut Self, value: Tagged_Union_Cell_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_Cell_Undefined::store(
            &raw mut (*this).module_namespace_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn deferred_module_namespace(this: *const Self) -> Tagged_Union_Cell_Undefined {
        (*this).deferred_module_namespace_.load()
    }

    #[inline]
    pub unsafe fn set_deferred_module_namespace(
        this: *mut Self,
        value: Tagged_Union_Cell_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Cell_Undefined::store(
            &raw mut (*this).deferred_module_namespace_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ExportsFinalized(this: *const Self) -> bool {
        let res: bool = (!IsUndefined_Tagged_HeapObject(Self::module_namespace(this).base)
            && IsJSModuleNamespace(Cell::value(
                Cast_Cell_Union_Cell_Undefined_Tagged(Self::module_namespace(this), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            )))
            || (!IsUndefined_Tagged_HeapObject(Self::deferred_module_namespace(this).base)
                && IsJSModuleNamespace(Cell::value(
                    Cast_Cell_Union_Cell_Undefined_Tagged(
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
    pub unsafe fn module(this: *const Self) -> Tagged_Module { (*this).module_.load() }

    #[inline]
    pub unsafe fn set_module(this: *mut Self, value: Tagged_Module, mode: WriteBarrierMode) {
        TaggedMember_Module::store(&raw mut (*this).module_, &raw mut (*this).base.base.base.base.base, value, mode);
    }
}

impl Module {
    #[inline]
    pub unsafe fn exception(this: *const Self) -> Tagged_Object { (*this).exception_.load() }

    #[inline]
    pub unsafe fn set_exception(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).exception_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn top_level_capability(this: *const Self) -> Tagged_Union_JSPromise_Undefined {
        (*this).top_level_capability_.load()
    }

    #[inline]
    pub unsafe fn set_top_level_capability(
        this: *mut Self,
        value: Tagged_Union_JSPromise_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_JSPromise_Undefined::store(
            &raw mut (*this).top_level_capability_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    // static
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

    // static
    pub unsafe fn FatalUnexpectedStatus(status: Module_Status, status_mask: u32) -> ! {
        rt::large!(expected, stringstream);
        stringstream::ctor(expected);
        let _expected = rt::guard(expected);
        let mut s: i32 = Self::kFirst;
        while s <= Self::kLast {
            'next: {
                if (status_mask & 1u32.wrapping_shl(s as u32)) == 0 {
                    break 'next;
                }
                if {
                    rt::temp!(t_1, string);
                    stringstream::str__const(t_1.p(), expected);
                    !string::empty(t_1.live())
                } {
                    op_shl_char_traits_i8_i8_ptr((expected as *mut u8).add(16) as *mut ostream, c", ".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr((expected as *mut u8).add(16) as *mut ostream, Self::StatusString(s));
            }
            s = s.wrapping_add(1);
        }
        {
            rt::temp!(t_2, string);
            V8_Fatal(
                c"Module in unexpected status %s (%d), expected one of {%s}".as_ptr(),
                rt::va!(
                    Self::StatusString(status),
                    status,
                    string::data({
                        stringstream::str__const(t_2.p(), expected);
                        t_2.live()
                    })
                ),
            )
        }
    }

    pub unsafe fn SetStatusInternal(this: *mut Self, new_status: Module_Status) { Self::set_status(this, new_status); }

    pub unsafe fn RecordErrorInternal(this: *mut Self, isolate: *mut Isolate, error: Tagged_Object) {
        let mut self_ = Tagged_SourceTextModule::new();
        if TryCast_SourceTextModule_Module_Tagged(Tagged_Module::new_Module_ptr(this), &raw mut self_) {
            // Revert to minimal SFI in case we have already been instantiating or
            // evaluating.
            SourceTextModule::set_code(
                self_.op_arrow(),
                Tagged_0e25::new_SharedFunctionInfo(SourceTextModule::GetSharedFunctionInfo(self_.op_arrow())),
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

    pub unsafe fn ResetGraph(mut isolate: *mut Isolate, module: Handle_Module) {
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
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_Module_1_2) {
        let mut stm = DirectHandle_SourceTextModule::new();
        if !TryCast_SourceTextModule_61f1(m, &raw mut stm) {
            Module::Reset(*(*this).isolate, m);
            return;
        }
        // Reset() clears requested_modules, so read it beforehand.
        let requested_modules = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            SourceTextModule::requested_modules(stm.op_arrow().op_arrow().op_arrow()),
            *(*this).isolate,
        );
        Module::Reset(*(*this).isolate, m);
        let requested_modules_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*requested_modules.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..requested_modules_len {
            let descendant = Handle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::get(
                    requested_modules.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                *(*this).isolate,
            );
            let mut requested_module = Handle_Module::new();
            if TryCast_Module_Object_Handle(descendant, &raw mut requested_module) {
                Module::ResetGraph(*(*this).isolate, requested_module);
            } else {
                rt::check!(
                    IsUndefined(descendant.op_deref()) || IsJSReceiver(descendant.op_deref()),
                    V8_Fatal,
                    c"IsUndefined(*descendant) || IsJSReceiver(*descendant)"
                );
            }
        }
    }
}

impl Module {
    pub unsafe fn Reset(isolate: *mut Isolate, module: DirectHandle_InState_Module_1_2) {
        // The namespace cells could have been created during ResolveExport for
        // 'export * as ns', reset them here.
        Self::set_module_namespace(
            module.op_arrow().op_arrow().op_arrow() as *mut Self,
            Tagged_Union_Cell_Undefined::new_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_deferred_module_namespace(
            module.op_arrow().op_arrow().op_arrow() as *mut Self,
            Tagged_Union_Cell_Undefined::new_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        let mut stm = DirectHandle_InState_SourceTextModule_1_2::new();
        if !TryCast_cbd9(module, &raw mut stm) {
            let exports =
                DirectHandle_ObjectHashTable::new_ObjectHashTable(HashTable_ObjectHashTable_132a::New_Isolate(
                    isolate,
                    *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        &raw const (*SyntheticModule::export_names(
                            Cast_SyntheticModule_a7eb(module.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                        )
                        .op_arrow())
                        .base
                        .base,
                    )),
                    allocation_type::kYoung,
                    USE_DEFAULT_MINIMUM_CAPACITY,
                ));
            Module_InState_Module_1_2::set_exports(
                module.op_arrow().op_arrow().op_arrow(),
                exports.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
            Self::TransitionStatus_0_DirectHandle_Module_1_2(module);
            return;
        }
        let exports = DirectHandle_ObjectHashTable::new_ObjectHashTable(HashTable_ObjectHashTable_132a::New_Isolate(
            isolate,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*SourceTextModule::regular_exports(
                    stm.op_arrow().op_arrow().op_arrow() as *const SourceTextModule
                )
                .op_arrow())
                .base
                .base,
            )),
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        SourceTextModule::Reset(isolate, stm);
        Module_InState_Module_1_2::set_exports(
            module.op_arrow().op_arrow().op_arrow(),
            exports.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::TransitionStatus_0_DirectHandle_Module_1_2(module);
    }

    pub unsafe fn GetException(this: *mut Self) -> Tagged_Object { Self::exception(this) }

    pub unsafe fn ResolveExport(
        isolate: *mut Isolate,
        module: Handle_Module,
        module_specifier: DirectHandle_String_,
        export_name: Handle_String_,
        loc: MessageLocation,
        must_resolve: bool,
        resolve_set: *mut Module_ResolveSet,
    ) -> MaybeHandle_Cell {
        let mut stm = Handle_SourceTextModule::new();
        if TryCast_SourceTextModule_Module_Handle(module, &raw mut stm) {
            SourceTextModule::ResolveExport(
                isolate,
                CheckedCast_c05c(stm, SourceLocation::CurrentIfDebug()),
                module_specifier,
                export_name,
                loc,
                must_resolve,
                resolve_set,
            )
        } else {
            SyntheticModule::ResolveExport(
                isolate,
                DirectHandle_4823::new_2f05(CheckedCast_888e(module, SourceLocation::CurrentIfDebug())),
                module_specifier,
                DirectHandle_String_::new_String_(export_name),
                loc,
                must_resolve,
            )
        }
    }

    pub unsafe fn Instantiate(
        isolate: *mut Isolate,
        module: Handle_Module,
        context: Local_Context,
        callbacks: *const Module_UserResolveCallbacks,
    ) -> bool {
        if !Self::PrepareInstantiate(isolate, module, context, callbacks) {
            Self::ResetGraph(isolate, module);
            return false;
        }
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"Instantiate".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut stack = ZoneForwardList_4c22::new(&raw mut zone);
        let _stack = rt::guard(&raw mut stack);
        let mut dfs_index: u32 = 0;
        let mut max_depth: u32 = 0;
        if !Self::FinishInstantiate(
            isolate,
            module,
            &raw mut stack,
            &raw mut dfs_index,
            &raw mut zone,
            1,
            &raw mut max_depth,
        ) {
            Self::ResetGraph(isolate, module);
            return false;
        }
        Histogram::AddSample(Counters::esm_modules_per_page(Isolate::counters(isolate)), dfs_index as i32);
        Histogram::AddSample(Counters::esm_import_graph_depth(Isolate::counters(isolate)), max_depth as i32);
        true
    }

    pub unsafe fn PrepareInstantiate(
        mut isolate: *mut Isolate,
        module: Handle_Module,
        mut context: Local_Context,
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
    pub unsafe fn call(this: *const Self, p1: DirectHandle_InState_Module_1_3_5_6_7) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_PrepareInstantiate_Lambda_272 {
    pub isolate: *mut *mut Isolate,
    pub context: *mut Local_Context,
    pub callbacks: *const Module_UserResolveCallbacks,
}

impl Module_PrepareInstantiate_Lambda_272 {
    #[inline]
    pub unsafe fn call(this: *const Self, unlinked: Handle_InState_Module_0) -> bool {
        let pre_linking = Module::TransitionStatus_1_Handle_Module_0(unlinked);
        let mut stack_check = StackLimitCheck::new(*(*this).isolate);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return false;
        }
        let mut stm = Handle_InState_SourceTextModule_1::new();
        if TryCast_2bb9(pre_linking, &raw mut stm) {
            SourceTextModule::PrepareInstantiate(
                *(*this).isolate,
                DirectHandle_InState_SourceTextModule_1::new_InState_SourceTextModule_1(stm),
                *(*this).context,
                (*this).callbacks,
            )
        } else {
            SyntheticModule::PrepareInstantiate(
                *(*this).isolate,
                DirectHandle_InState_SyntheticModule_1::new_InState_SyntheticModule_1(Cast_178d(
                    pre_linking,
                    SourceLocation::CurrentIfDebug(),
                )),
                *(*this).context,
            )
        }
    }
}

impl Module {
    pub unsafe fn FinishInstantiate(
        mut isolate: *mut Isolate,
        module: Handle_Module,
        mut stack: *mut ZoneForwardList_4c22,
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
    pub unsafe fn call(this: *const Self, p1: DirectHandle_InState_Module_2_3_5_6_7) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_FinishInstantiate_Lambda_297 {
    pub isolate: *mut *mut Isolate,
    pub stack: *mut *mut ZoneForwardList_4c22,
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
        if TryCast_2bb9(pre_linking, &raw mut stm) {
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
                Cast_178d(pre_linking, SourceLocation::CurrentIfDebug()),
            )
        }
    }
}

impl Module {
    // https://tc39.es/ecma262/#sec-moduleevaluation
    pub unsafe fn Evaluate(
        mut isolate: *mut Isolate,
        mut module: Handle_Module,
        mut debug_event: bool,
        mut body_threw: *mut bool,
    ) -> MaybeDirectHandle_JSPromise {
        // 3. If module.[[Status]] is either EVALUATING-ASYNC or EVALUATED, then
        // A synthetic module has no dependencies, so it is its own cycle root.
        let mut stm = Handle_SourceTextModule::new();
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
        if IsJSPromise_Tagged_HeapObject(Self::top_level_capability(module.op_arrow().op_arrow()).base) {
            let capability = DirectHandle_JSPromise::new_Tagged_JSPromise(
                Cast_JSPromise_9add(
                    Self::top_level_capability(module.op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            return MaybeDirectHandle_JSPromise::new_JSPromise(capability);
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
    pub unsafe fn call(this: *const Self, m: Handle_InState_SourceTextModule_3) -> Handle_Module {
        Handle_Module::new_InState_SourceTextModule_3(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_334 {
    pub isolate: *mut *mut Isolate,
}

impl Module_Evaluate_Lambda_334 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_SourceTextModule_5_6) -> Handle_Module {
        // a. If module.[[CycleRoot]] is not EMPTY, then
        //   i. Set module to module.[[CycleRoot]].
        Handle_Module::new_SourceTextModule(Module_InState_SourceTextModule_5_6::GetCycleRoot_Isolate_ptr(
            m.op_arrow().op_arrow().op_arrow(),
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
    pub unsafe fn call(this: *const Self, m: Handle_InState_SourceTextModule_7) -> Handle_Module {
        // a. If module.[[CycleRoot]] is not EMPTY, then
        //   i. Set module to module.[[CycleRoot]].
        let mut cycle_root = Handle_SourceTextModule::new();
        if Module_InState_SourceTextModule_7::TryGetCycleRoot(m.op_arrow().op_arrow(), *(*this).isolate)
            .ToHandle_SourceTextModule(&raw mut cycle_root)
        {
            return Handle_Module::new_SourceTextModule(cycle_root);
        }
        Handle_Module::new_InState_SourceTextModule_7(m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_386 {
    pub isolate: *mut *mut Isolate,
}

impl Module_Evaluate_Lambda_386 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_Module_5) -> MaybeDirectHandle_JSPromise {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromise(
            Isolate::factory(*(*this).isolate),
            DirectHandle_Object::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            m.op_arrow().op_arrow().op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::new_JSPromise(capability.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.a returns 0.
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle_JSPromise::new_JSPromise(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_Evaluate_Lambda_396 {
    pub isolate: *mut *mut Isolate,
}

impl Module_Evaluate_Lambda_396 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_Module_6) -> MaybeDirectHandle_JSPromise {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromise(
            Isolate::factory(*(*this).isolate),
            DirectHandle_Object::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            m.op_arrow().op_arrow().op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::new_JSPromise(capability.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.a returns 0.
        // 10.c.iii. Perform ! Call(capability.[[Resolve]], undefined,
        //                          « undefined »).
        if JSPromise::Resolve(
            capability,
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
            )),
        )
        .base
        .is_null()
        {
            Module::set_top_level_capability(
                m.op_arrow().op_arrow().op_arrow() as *mut Module,
                Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(
                    ReadOnlyRoots::new_Isolate_ptr(*(*this).isolate).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle_JSPromise::new();
        }
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle_JSPromise::new_JSPromise(capability)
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
    pub unsafe fn call(this: *const Self, m: DirectHandle_InState_Module_7) -> MaybeDirectHandle_JSPromise {
        // 6. Let capability be ! NewPromiseCapability(%Promise%).
        let capability = DirectHandle_JSPromise::new_JSPromise(Factory::NewJSPromise(
            Isolate::factory(*(*this).isolate),
            DirectHandle_Object::new(),
        ));
        // 7. Set module.[[TopLevelCapability]] to capability.
        Module::set_top_level_capability(
            m.op_arrow().op_arrow().op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::new_JSPromise(capability.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        // 8. InnerModuleEvaluation step 2.b returns module.[[EvaluationError]].
        // 9.d. Perform ! Call(capability.[[Reject]], undefined,
        //                     « result.[[Value]] »).
        if JSPromise::Reject(
            capability,
            direct_handle_Object(
                Module::GetException(m.op_arrow().op_arrow().op_arrow() as *mut Module),
                *(*this).isolate,
            ),
            *(*this).debug_event,
        )
        .base
        .is_null()
        {
            Module::set_top_level_capability(
                m.op_arrow().op_arrow().op_arrow() as *mut Module,
                Tagged_Union_JSPromise_Undefined::new_ReadOnly_Undefined(
                    ReadOnlyRoots::new_Isolate_ptr(*(*this).isolate).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle_JSPromise::new();
        }
        // 11. Return capability.[[Promise]].
        MaybeDirectHandle_JSPromise::new_JSPromise(capability)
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
    pub unsafe fn call(this: *const Self, linked: Handle_InState_Module_3) -> MaybeDirectHandle_JSPromise {
        let mut stm = Handle_InState_SourceTextModule_3::new();
        if TryCast_3a6c(linked, &raw mut stm) {
            SourceTextModule::Evaluate(*(*this).isolate, stm, *(*this).debug_event, *(*this).body_threw)
        } else {
            SyntheticModule::Evaluate(
                *(*this).isolate,
                DirectHandle_InState_SyntheticModule_3::new_InState_SyntheticModule_3(Cast_37b3(
                    linked,
                    SourceLocation::CurrentIfDebug(),
                )),
            )
        }
    }
}

impl Module {
    // https://tc39.es/proposal-defer-import-eval/#sec-EvaluateModuleSync
    pub unsafe fn EvaluateModuleSync(isolate: *mut Isolate, module: Handle_Module) -> bool {
        // 2. If ReadyForSyncExecution(module) is false, throw a TypeError exception.
        {
            let mut zone = rt::room!(Zone);
            Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"EvaluateModuleSync".as_ptr());
            let _zone = rt::guard(&raw mut zone);
            let mut seen_modules = rt::room!(UnorderedModuleSet);
            UnorderedModuleSet::ctor(&raw mut seen_modules, &raw mut zone);
            let _seen_modules = rt::guard(&raw mut seen_modules);
            if !SourceTextModule::ReadyForSyncExecution(isolate, module, &raw mut seen_modules) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(Isolate::factory(isolate), message_template::kNotReadyForSyncExec)
                            .op_deref()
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
        let mut promise = DirectHandle_JSPromise::new();
        let mut body_threw: bool = false;
        if !Self::Evaluate(isolate, module, false, &raw mut body_threw).ToHandle_JSPromise(&raw mut promise) {
            return false;
        }
        // 5. If promise.[[PromiseState]] is REJECTED, then
        if JSPromise::status(promise.op_arrow().op_arrow().op_arrow()) as i32 == Promise::kRejected as i32 {
            // a. If promise.[[PromiseIsHandled]] is false, perform
            //    HostPromiseRejectionTracker(promise, "handle").
            if !JSPromise::has_handler(promise.op_arrow().op_arrow().op_arrow()) {
                Isolate::ReportPromiseReject(
                    isolate,
                    promise,
                    DirectHandle_Object::new(),
                    kPromiseHandlerAddedAfterReject,
                );
                if Isolate::CheckTerminationAfterCallback(isolate) {
                    return false;
                }
            }
            // b. Set promise.[[PromiseIsHandled]] to true.
            JSPromise::set_has_handler(promise.op_arrow().op_arrow().op_arrow(), true);
            // c. Throw promise.[[PromiseResult]].
            // If a module body threw during this evaluation, the debugger already
            // reported the exception at its original throw site.
            let mut suppress_debug = optional_SuppressDebug::new();
            let _suppress_debug = rt::guard(&raw mut suppress_debug);
            if body_threw {
                optional_SuppressDebug::emplace_Debug_ptr_0(&raw mut suppress_debug, &mut Isolate::debug(isolate));
            }
            Isolate::Throw(
                isolate,
                JSPromise::result(promise.op_arrow().op_arrow().op_arrow()),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        // 6. Return UNUSED.
        true
    }

    pub unsafe fn GetModuleNamespaceCell(
        isolate: *mut Isolate,
        module: Handle_Module,
        phase: ModuleImportPhase,
    ) -> Handle_Cell {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let maybe_cell = Tagged_Object::new_TaggedImpl_1_usize(
            (if phase == module_import_phase::kEvaluation {
                Self::module_namespace(module.op_arrow().op_arrow())
            } else {
                Self::deferred_module_namespace(module.op_arrow().op_arrow())
            })
            .base
            .base,
        );
        if !IsUndefined(maybe_cell) {
            return handle_Cell(Cast_Cell_Object_Tagged(maybe_cell, SourceLocation::CurrentIfDebug()), isolate);
        }
        let cell = Factory::NewCell(Isolate::factory(isolate));
        if phase == module_import_phase::kEvaluation {
            Self::set_module_namespace(
                module.op_arrow().op_arrow(),
                Tagged_Union_Cell_Undefined::new_Cell(cell.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_deferred_module_namespace(
                module.op_arrow().op_arrow(),
                Tagged_Union_Cell_Undefined::new_Cell(cell.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        cell
    }

    pub unsafe fn GetModuleNamespace(
        mut isolate: *mut Isolate,
        module: Handle_Module,
        phase: ModuleImportPhase,
    ) -> DirectHandle_JSModuleNamespace {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let ns_cell = DirectHandle_Cell::new_Cell(Self::GetModuleNamespaceCell(isolate, module, phase));
        let cur = Cell::value(ns_cell.op_arrow().op_arrow().op_arrow());
        if !IsUndefined(cur) {
            return direct_handle_JSModuleNamespace(
                Cast_JSModuleNamespace_Object_Tagged(cur, SourceLocation::CurrentIfDebug()),
                isolate,
            );
        }
        // Collect the export names.
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"GetModuleNamespace".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let mut visited = rt::room!(UnorderedModuleSet);
        UnorderedModuleSet::ctor(&raw mut visited, &raw mut zone);
        let _visited = rt::guard(&raw mut visited);
        let mut stm = Handle_SourceTextModule::new();
        if TryCast_SourceTextModule_Module_Handle(module, &raw mut stm) {
            SourceTextModule::FetchStarExports(
                isolate,
                CheckedCast_299e(stm, SourceLocation::CurrentIfDebug()),
                &raw mut zone,
                &raw mut visited,
            );
        }
        let exports = DirectHandle_ObjectHashTable::new_Tagged_ObjectHashTable(
            Self::exports(module.op_arrow().op_arrow()),
            isolate,
        );
        let mut names = ZoneVector_Handle_String_::new(&raw mut zone);
        ZoneVector_Handle_String_::reserve(
            &raw mut names,
            HashTableBase::NumberOfElements(&raw const (*exports.op_arrow().op_arrow().op_arrow()).base.base.base)
                as usize,
        );
        let mut skipped_then: bool = false;
        let mut range_1 =
            HashTableBase::IterateEntries(&raw const (*exports.op_arrow().op_arrow().op_arrow()).base.base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let mut key = Tagged_Object::new();
                if !HashTable_ObjectHashTable_132a::ToKey_ReadOnlyRoots(
                    &raw mut (*exports.op_arrow().op_arrow().op_arrow()).base.base,
                    roots,
                    i,
                    &raw mut key,
                ) {
                    break 'next;
                }
                // https://tc39.es/proposal-defer-import-eval/#sec-getmodulenamespace
                // Deferred namespaces never expose a "then" export, so that awaiting
                // import.defer() resolves to the namespace itself.
                if phase == module_import_phase::kDefer && key.base.op_eq_1_usize(roots.then_string().base.base.base) {
                    skipped_then = true;
                    break 'next;
                }
                ZoneVector_Handle_String_::push_back(
                    &raw mut names,
                    &mut handle_String_(Cast_String__Object_Tagged(key, SourceLocation::CurrentIfDebug()), isolate),
                );
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Sort them alphabetically.
        sort_Handle_String__ptr_Lambda(
            ZoneVector_Handle_String_::begin(&raw mut names),
            ZoneVector_Handle_String_::end(&raw mut names),
            Module_GetModuleNamespace_Lambda { isolate: &raw mut isolate },
        );
        // Create the namespace object (initially empty).
        let ns: DirectHandle_JSModuleNamespace = if phase == module_import_phase::kEvaluation {
            Factory::NewJSModuleNamespace(Isolate::factory(isolate))
        } else {
            DirectHandle_JSModuleNamespace::new_JSDeferredModuleNamespace(Factory::NewJSDeferredModuleNamespace(
                Isolate::factory(isolate),
            ))
        };
        JSModuleNamespace::set_module(ns.op_arrow().op_arrow().op_arrow(), module.op_deref(), UPDATE_WRITE_BARRIER);
        Cell::set_value(
            ns_cell.op_arrow().op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(ns.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        // Create the properties in the namespace object. Transition the object
        // to dictionary mode so that property addition is faster.
        let attr: PropertyAttributes = DONT_DELETE;
        JSObject::NormalizeProperties(
            isolate,
            DirectHandle_JSObject::new_JSModuleNamespace(ns),
            CLEAR_INOBJECT_PROPERTIES,
            ZoneVector_Handle_String_::size(&raw const names) as i32,
            c"JSModuleNamespace".as_ptr(),
        );
        JSObject::NormalizeElements(isolate, DirectHandle_JSObject::new_JSModuleNamespace(ns));
        let module_namespace_property_accessor = DirectHandle_AccessorInfo::new_AccessorInfo(
            Factory::module_namespace_property_accessor(Isolate::factory(isolate)),
        );
        for name in
            rt::each(ZoneVector_Handle_String_::begin(&raw mut names), ZoneVector_Handle_String_::end(&raw mut names))
        {
            let mut index: u32 = 0;
            if String_::AsArrayIndex((*name).op_arrow().op_arrow(), &raw mut index) {
                JSObject::SetNormalizedElement(
                    DirectHandle_JSObject::new_JSModuleNamespace(ns),
                    index,
                    DirectHandle_Object::new_AccessorInfo_DirectHandle_AccessorInfo(module_namespace_property_accessor),
                    PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                        property_kind::kAccessor,
                        attr,
                        property_cell_type::kMutable,
                        0,
                    ),
                );
            } else {
                JSObject::SetNormalizedProperty(
                    DirectHandle_JSObject::new_JSModuleNamespace(ns),
                    DirectHandle_Name::new_String_(*name),
                    DirectHandle_Object::new_AccessorInfo_DirectHandle_AccessorInfo(module_namespace_property_accessor),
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
        Maybe_bool::ToChecked(&JSObject::PreventExtensions(
            isolate,
            DirectHandle_JSObject::new_JSModuleNamespace(ns),
            kThrowOnError,
        ));
        // Optimize the namespace object as a prototype, for two reasons:
        // - The object's map is guaranteed not to be shared. ICs rely on this.
        // - We can store a pointer from the map back to the namespace object.
        //   Turbofan can use this for inlining the access.
        JSObject::OptimizeAsPrototype(DirectHandle_JSObject::new_JSModuleNamespace(ns), true);
        let proto_info = Map::GetOrCreatePrototypeInfo_DirectHandle_JSReceiver(
            DirectHandle_JSReceiver::new_JSModuleNamespace(ns),
            isolate,
        );
        PrototypeInfo::set_module_namespace(
            proto_info.op_arrow().op_arrow().op_arrow(),
            Tagged_0862::new_JSModuleNamespace(ns.op_deref()),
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
    pub unsafe fn call(this: *const Self, a: Handle_String_, b: Handle_String_) -> bool {
        String_::Compare(*(*this).isolate, DirectHandle_String_::new_String_(a), DirectHandle_String_::new_String_(b))
            == comparison_result::kLessThan
    }
}

impl JSModuleNamespace {
    pub unsafe fn HasExport(this: *mut Self, isolate: *mut Isolate, name: DirectHandle_String_) -> bool {
        let object = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                Module::exports(Self::module(this).op_arrow()).op_arrow()
                    as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                DirectHandle_Object::new_String__DirectHandle_String_(name),
            ),
            isolate,
        );
        !IsTheHole(object.op_deref())
    }

    pub unsafe fn GetExport(
        this: *mut Self,
        isolate: *mut Isolate,
        name: DirectHandle_String_,
    ) -> MaybeDirectHandle_Object {
        let object = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                Module::exports(Self::module(this).op_arrow()).op_arrow()
                    as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                DirectHandle_Object::new_String__DirectHandle_String_(name),
            ),
            isolate,
        );
        if IsTheHole(object.op_deref()) {
            return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Cell::value(Cast_Cell_Object_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()),
            isolate,
        );
        if IsTdzHole(value.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewReferenceError_DirectHandle_String_(
                        Isolate::factory(isolate__),
                        message_template::kAccessedUninitializedVariable,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
    }

    // static
    pub unsafe fn MaybeCountMissingDefaultWithStarExport(it: *mut LookupIterator) {
        if LookupIterator::IsElement(it) {
            return;
        }
        let isolate = LookupIterator::isolate(it);
        let default_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::default_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        if LookupIterator::name(it).op_deref().base.base.op_ne_1_usize(default_string.op_deref().base.base) {
            return;
        }
        let ns = LookupIterator::GetHolder_JSModuleNamespace(it);
        if Self::HasExport(ns.op_arrow().op_arrow().op_arrow(), isolate, default_string) {
            return;
        }
        let module = Self::module(ns.op_arrow().op_arrow().op_arrow());
        if !IsSourceTextModule_Tagged_HeapObject(module.base) {
            return;
        }
        if !SourceTextModuleInfo::HasStarExports(
            SourceTextModule::info(
                Cast_SourceTextModule_Module_Tagged(module, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
            .op_arrow(),
        ) {
            return;
        }
        Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kModuleNamespaceMissingDefaultWithStarExport);
    }

    pub unsafe fn GetPropertyAttributes(it: *mut LookupIterator) -> Maybe_PropertyAttributes {
        let object = LookupIterator::GetHolder_JSModuleNamespace(it);
        let name = Cast_String__Name_DirectHandle(LookupIterator::GetName(it), SourceLocation::CurrentIfDebug());
        let isolate = LookupIterator::isolate(it);
        let lookup = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                Module::exports(Self::module(object.op_arrow().op_arrow().op_arrow()).op_arrow()).op_arrow()
                    as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                DirectHandle_Object::new_String__DirectHandle_String_(name),
            ),
            isolate,
        );
        if IsTheHole(lookup.op_deref()) {
            return Just_PropertyAttributes(ABSENT);
        }
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Cell::value(
                Cast_Cell_Object_DirectHandle(lookup, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
            ),
            isolate,
        );
        if IsTdzHole(value.op_deref()) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewReferenceError_DirectHandle_String_(
                        Isolate::factory(isolate),
                        message_template::kNotDefined,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Nothing_PropertyAttributes();
        }
        if IsJSDeferredModuleNamespace_Tagged_HeapObject(object.op_deref().base) {
            Just_PropertyAttributes(DONT_DELETE)
        } else {
            Just_PropertyAttributes(LookupIterator::property_attributes(it))
        }
    }
}

impl JSDeferredModuleNamespace {
    // https://tc39.es/proposal-defer-import-eval/#sec-GetModuleExportsList
    pub unsafe fn EvaluateModuleSync(isolate: *mut Isolate, holder: DirectHandle_JSDeferredModuleNamespace) {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_bool(&mut Module::EvaluateModuleSync(
            isolate,
            handle_Module(
                JSModuleNamespace::module(holder.op_arrow().op_arrow().op_arrow() as *const JSModuleNamespace),
                isolate,
            ),
        ))];
    }

    pub unsafe fn TriggersEvaluation(it: *mut LookupIterator) -> bool {
        let ns = LookupIterator::GetHolder_JSModuleNamespace(it);
        if IsJSDeferredModuleNamespace_Tagged_HeapObject(ns.op_deref().base) {
            let isolate = LookupIterator::isolate(it);
            let name = LookupIterator::GetName(it);
            // https://tc39.es/proposal-defer-import-eval/#sec-IsSymbolLikeNamespaceKey
            if name
                .op_deref()
                .base
                .base
                .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).then_string().base.base.base)
                || IsSymbol_Tagged_HeapObject(name.op_deref().base)
            {
                return false;
            }
            return Module::status(JSModuleNamespace::module(ns.op_arrow().op_arrow().op_arrow()).op_arrow())
                != Module::kEvaluated;
        }
        false
    }
}

impl JSModuleNamespace {
    // ES
    // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-defineownproperty-p-desc
    // static
    pub unsafe fn DefineOwnProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSModuleNamespace,
        key: DirectHandle_Object,
        desc: *mut PropertyDescriptor,
        should_throw: Maybe_ShouldThrow,
    ) -> Maybe_bool {
        // 1. If Type(P) is Symbol, return OrdinaryDefineOwnProperty(O, P, Desc).
        if IsSymbol(key.op_deref()) {
            return JSReceiver::OrdinaryDefineOwnProperty_DirectHandle_Object(
                isolate,
                DirectHandle_JSObject::new_JSModuleNamespace(object),
                key,
                desc,
                should_throw,
            );
        }
        // 2. Let current be ? O.[[GetOwnProperty]](P).
        let mut lookup_key = rt::room!(PropertyKey);
        PropertyKey::ctor_Object_DirectHandle(&raw mut lookup_key, isolate, key);
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSModuleNamespace(object),
            lookup_key,
            LookupIterator::OWN,
        );
        let mut current = PropertyDescriptor::new();
        let has_own = JSReceiver::GetOwnPropertyDescriptor(&raw mut it, &raw mut current);
        if has_own.IsEmpty() {
            return Nothing_bool();
        }
        // 3. If current is undefined, return false.
        // 4. If Desc.[[Configurable]] is present and has value true, return false.
        // 5. If Desc.[[Enumerable]] is present and has value false, return false.
        // 6. If ! IsAccessorDescriptor(Desc) is true, return false.
        // 7. If Desc.[[Writable]] is present and has value false, return false.
        // 8. If Desc.[[Value]] is present, return
        //    SameValue(Desc.[[Value]], current.[[Value]]).
        if !Maybe_bool::FromJust_const(&raw const has_own)
            || (PropertyDescriptor::has_configurable(desc) && PropertyDescriptor::configurable(desc))
            || (PropertyDescriptor::has_enumerable(desc) && !PropertyDescriptor::enumerable(desc))
            || PropertyDescriptor::IsAccessorDescriptor(desc)
            || (PropertyDescriptor::has_writable(desc) && !PropertyDescriptor::writable(desc))
            || (PropertyDescriptor::has_value(desc)
                && !Object::SameValue(
                    PropertyDescriptor::value(desc).op_deref().base,
                    PropertyDescriptor::value(&raw const current).op_deref().base,
                ))
        {
            if GetShouldThrow(isolate, should_throw) as i32 == kDontThrow as i32 {
                return Just_bool_148(false);
            } else {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_Object(
                            Isolate::factory(isolate),
                            message_template::kRedefineDisallowed,
                            key,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        Just_bool_148(true)
    }
}

impl Module {
    pub unsafe fn IsGraphAsync(this: *const Self, isolate: *mut Isolate) -> bool {
        // Only SourceTextModules may be async.
        if !Is_SourceTextModule(this as *const HeapObject) {
            return false;
        }
        let root = Cast_SourceTextModule_Module(this, SourceLocation::CurrentIfDebug());
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, Isolate::allocator(isolate), c"IsGraphAsync".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        let bucket_count: usize = 2;
        let mut visited = rt::room!(ZoneUnorderedSet_Tagged_SourceTextModule_Hash);
        ZoneUnorderedSet_Tagged_SourceTextModule_Hash::ctor(&raw mut visited, &raw mut zone, bucket_count);
        let _visited = rt::guard(&raw mut visited);
        let mut worklist = ZoneVector_Tagged_SourceTextModule::new(&raw mut zone);
        unordered_set_2a12::insert(&raw mut visited.base, &raw const root);
        ZoneVector_Tagged_SourceTextModule::push_back(&raw mut worklist, &raw const root);
        loop {
            let current = *ZoneVector_Tagged_SourceTextModule::back(&raw mut worklist);
            ZoneVector_Tagged_SourceTextModule::pop_back(&raw mut worklist);
            if SourceTextModule::has_toplevel_await(current.op_arrow()) {
                return true;
            }
            let requested_modules = SourceTextModule::requested_modules(current.op_arrow());
            let requested_modules_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*requested_modules.op_arrow()).base.base,
            ));
            for i in 0..requested_modules_len {
                let raw_descendant = TaggedArrayBase_FixedArray_Object::get(
                    requested_modules.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                // The current module must have been linked as the root has been linked.
                // If the request is a source phase import, the descendant can be a
                // JavaScript object, and it can not be async. Skip it.
                // If the request is an evaluation phase import, the descendant can be
                // either a SourceTextModule or a SyntheticModule. Visit it if it is a
                // SourceTextModule.
                if IsSourceTextModule(raw_descendant) {
                    let descendant =
                        Cast_SourceTextModule_Object_Tagged(raw_descendant, SourceLocation::CurrentIfDebug());
                    let cycle: bool = !unordered_set_2a12::insert(&raw mut visited.base, &raw const descendant).second;
                    if !cycle {
                        ZoneVector_Tagged_SourceTextModule::push_back(&raw mut worklist, &raw const descendant);
                    }
                }
            }
            if ZoneVector_Tagged_SourceTextModule::empty(&raw const worklist) {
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
    pub exports_: TaggedMember_ObjectHashTable,
    pub hash_: TaggedMember_Smi,
    pub status_: TaggedMember_Smi,
    pub module_namespace_: TaggedMember_Union_Cell_Undefined,
    pub deferred_module_namespace_: TaggedMember_Union_Cell_Undefined,
    pub exception_: TaggedMember_Object,
    pub top_level_capability_: TaggedMember_Union_JSPromise_Undefined,
}

// A module only ever moves forward through these states (see
// IsValidTransition, TransitionStatus, and RecordError):
//
//   kUnlinked -> kPreLinking -> kLinking -> kLinked -> kEvaluating
//
//   kPreLinking -> kLinked            (synthetic modules skip kLinking)
//   kPreLinking -> kUnlinked          (failed link resets the graph)
//   kLinking    -> kUnlinked          (failed link resets the graph)
//
//   kEvaluating -> kEvaluatingAsync -> kEvaluated
//   kEvaluating -> kEvaluated
//   kEvaluating -> kEvaluatedError
//   kEvaluatingAsync -> kEvaluatedError
//
// kEvaluating means the module is on the DFS stack of an in-progress
// Evaluate() call. kEvaluatedError is the spec's EVALUATED with a non-empty
// [[EvaluationError]]: {exception} holds the error, or null if a termination
// exception aborted evaluation. When Evaluate() fails, every module on its
// DFS stack becomes kEvaluatedError.
//
// {top_level_capability} is the promise returned by Evaluate(). Evaluate()
// redirects to the cycle root of an already evaluated strongly connected
// component, so the capability lives on cycle roots (and on synthetic
// modules) and mirrors their status: pending while kEvaluating or
// kEvaluatingAsync, fulfilled when kEvaluated, and rejected with {exception}
// when kEvaluatedError (dropped to undefined if termination prevented
// rejecting it, in which case a later Evaluate() materializes a fresh
// capability rejected with null). These are steady-state invariants:
// JSPromise resolution runs embedder hooks before the promise changes state,
// so they are asserted where the capability is used, not in the heap
// verifier.
pub type Module_Status = i32;
impl Module {
    pub const kFirst: Module_Status = 0;
    pub const kUnlinked: Module_Status = Module::kFirst;
    pub const kPreLinking: Module_Status = 1;
    pub const kLinking: Module_Status = 2;
    pub const kLinked: Module_Status = 3;
    pub const kEvaluating: Module_Status = 4;
    pub const kEvaluatingAsync: Module_Status = 5;
    pub const kEvaluated: Module_Status = 6;
    pub const kEvaluatedError: Module_Status = 7;
    pub const kLast: Module_Status = Module::kEvaluatedError;

    #[inline]
    pub unsafe fn IsStateIn_3(s: Module_Status) -> bool { s == 3 }

    #[inline]
    pub unsafe fn IsStateIn_2_3_4_5_6_7(s: Module_Status) -> bool {
        s == 2 || (s == 3 || (s == 4 || (s == 5 || (s == 6 || s == 7))))
    }

    #[inline]
    pub unsafe fn IsStateIn_1_2_3_5_6_7(s: Module_Status) -> bool {
        s == 1 || (s == 2 || (s == 3 || (s == 5 || (s == 6 || s == 7))))
    }

    #[inline]
    pub unsafe fn IsStateIn_1_2(s: Module_Status) -> bool { s == 1 || s == 2 }

    #[inline]
    pub unsafe fn IsStateIn_1(s: Module_Status) -> bool { s == 1 }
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
    pub unsafe fn module_callback(&self) -> *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal_Module> {
        &raw const *self as *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal_Module>
    }

    #[inline(always)]
    pub unsafe fn source_callback(&self) -> *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal_Object> {
        (&raw const *self as *mut u8).add(8) as *mut Option<unsafe fn(usize, usize, usize, usize) -> MaybeLocal_Object>
    }

    #[inline(always)]
    pub unsafe fn module_callback_by_index(&self) -> *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal_Module> {
        (&raw const *self as *mut u8).add(16) as *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal_Module>
    }

    #[inline(always)]
    pub unsafe fn source_callback_by_index(&self) -> *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal_Object> {
        (&raw const *self as *mut u8).add(24) as *mut Option<unsafe fn(usize, usize, usize) -> MaybeLocal_Object>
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
    // Checked state transitions; the allowed edges are statically verified
    // against IsValidTransition.
    #[inline]
    pub unsafe fn TransitionStatus_6_DirectHandle_SyntheticModule_4(
        module: DirectHandle_InState_SyntheticModule_4,
    ) -> DirectHandle_InState_SyntheticModule_6 {
        rt::check!(
            Self::status(&raw const (*module.op_arrow().op_arrow().op_arrow()).base.base) == 4,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(&raw mut (*module.op_arrow().op_arrow().op_arrow()).base.base, 6);
        UncheckedCast_3b3d(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_6_Handle_SourceTextModule_4(
        module: Handle_InState_SourceTextModule_4,
    ) -> Handle_InState_SourceTextModule_6 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow() as *const Self) == 4,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().op_arrow() as *mut Self, 6);
        UncheckedCast_4194(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_6_Handle_SourceTextModule_5(
        module: Handle_InState_SourceTextModule_5,
    ) -> Handle_InState_SourceTextModule_6 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow() as *const Self) == 5,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().op_arrow() as *mut Self, 6);
        UncheckedCast_1d7e(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_4_DirectHandle_SyntheticModule_3(
        module: DirectHandle_InState_SyntheticModule_3,
    ) -> DirectHandle_InState_SyntheticModule_4 {
        rt::check!(
            Self::status(&raw const (*module.op_arrow().op_arrow().op_arrow()).base.base) == 3,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(&raw mut (*module.op_arrow().op_arrow().op_arrow()).base.base, 4);
        UncheckedCast_a126(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_4_Handle_SourceTextModule_3(
        module: Handle_InState_SourceTextModule_3,
    ) -> Handle_InState_SourceTextModule_4 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow() as *const Self) == 3,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().op_arrow() as *mut Self, 4);
        UncheckedCast_aa22(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_5_Handle_SourceTextModule_4(
        module: Handle_InState_SourceTextModule_4,
    ) -> Handle_InState_SourceTextModule_5 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow() as *const Self) == 4,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().op_arrow() as *mut Self, 5);
        UncheckedCast_4a44(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_0_DirectHandle_Module_1_2(
        module: DirectHandle_InState_Module_1_2,
    ) -> DirectHandle_InState_Module_0 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow().op_arrow() as *const Self) == 1
                || Self::status(module.op_arrow().op_arrow().op_arrow() as *const Self) == 2,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().op_arrow().op_arrow() as *mut Self, 0);
        UncheckedCast_InState_Module_0_e434(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_3_Handle_SourceTextModule_2(
        module: Handle_InState_SourceTextModule_2,
    ) -> Handle_InState_SourceTextModule_3 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow() as *const Self) == 2,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().op_arrow() as *mut Self, 3);
        UncheckedCast_9ff4(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_3_Handle_SyntheticModule_1(
        module: Handle_InState_SyntheticModule_1,
    ) -> Handle_InState_SyntheticModule_3 {
        rt::check!(
            Self::status(&raw const (*module.op_arrow().op_arrow()).base.base) == 1,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(&raw mut (*module.op_arrow().op_arrow()).base.base, 3);
        UncheckedCast_1d03(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_2_Handle_SourceTextModule_1(
        module: Handle_InState_SourceTextModule_1,
    ) -> Handle_InState_SourceTextModule_2 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow() as *const Self) == 1,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().op_arrow() as *mut Self, 2);
        UncheckedCast_2401(module)
    }

    #[inline]
    pub unsafe fn TransitionStatus_1_Handle_Module_0(module: Handle_InState_Module_0) -> Handle_InState_Module_1 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow() as *const Self) == 0,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::SetStatusInternal(module.op_arrow().op_arrow() as *mut Self, 1);
        UncheckedCast_InState_Module_1_d3bc(module)
    }

    // Transitions from kEvaluating or kEvaluatingAsync to kEvaluatedError.
    // Records [error] as {exception} (null for a termination exception) and, for
    // source text modules, drops the generator and ends async evaluation.
    #[inline]
    pub unsafe fn RecordError_DirectHandle_SourceTextModule_4(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_4,
        error: DirectHandle_Object,
    ) -> DirectHandle_InState_SourceTextModule_7 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow().op_arrow() as *const Self) == 4,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::RecordErrorInternal(module.op_arrow().op_arrow().op_arrow() as *mut Self, isolate, error.op_deref());
        UncheckedCast_214a(module)
    }

    #[inline]
    pub unsafe fn RecordError_DirectHandle_SourceTextModule_5(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SourceTextModule_5,
        error: DirectHandle_Object,
    ) -> DirectHandle_InState_SourceTextModule_7 {
        rt::check!(
            Self::status(module.op_arrow().op_arrow().op_arrow() as *const Self) == 5,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::RecordErrorInternal(module.op_arrow().op_arrow().op_arrow() as *mut Self, isolate, error.op_deref());
        UncheckedCast_bcb9(module)
    }

    #[inline]
    pub unsafe fn RecordError_DirectHandle_SyntheticModule_4(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SyntheticModule_4,
        error: DirectHandle_Object,
    ) -> DirectHandle_InState_SyntheticModule_7 {
        rt::check!(
            Self::status(&raw const (*module.op_arrow().op_arrow().op_arrow()).base.base) == 4,
            V8_Fatal,
            c"((module->status() == kStates) || ...)"
        );
        Self::RecordErrorInternal(
            &raw mut (*module.op_arrow().op_arrow().op_arrow()).base.base,
            isolate,
            error.op_deref(),
        );
        UncheckedCast_813b(module)
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_956db {
    pub isolate_bytes: [u8; 8],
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
pub struct internal_Module_Overloaded_Lambda_Lambda_35650 {
    pub isolate_bytes: [u8; 8],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct internal_Module_Overloaded_Lambda_Lambda_e3428 {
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
pub struct Module_InState_Module_6 {
    pub base: Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_Module_7 {
    pub base: Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_Module_5 {
    pub base: Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_Module_0 {
    pub base: Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_Module_3 {
    pub base: Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_Module_1_2 {
    pub base: Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_Module_1 {
    pub base: Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_6 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_7 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_4_5 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_4 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_5_6 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_5 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_3_6 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_3 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_2_3_4_5_6_7 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_2 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_1_2_3_5_6_7 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_1_2 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SourceTextModule_1 {
    pub base: SourceTextModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SyntheticModule_6 {
    pub base: SyntheticModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SyntheticModule_4 {
    pub base: SyntheticModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SyntheticModule_3 {
    pub base: SyntheticModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SyntheticModule_1_2_3_5_6_7 {
    pub base: SyntheticModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Module_InState_SyntheticModule_1 {
    pub base: SyntheticModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_InState_SourceTextModule_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_48ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_d760 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_InState_SourceTextModule_1_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_InState_SourceTextModule_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_bae5 {
    pub _empty: u8,
}

impl CastTraits_InState_SourceTextModule_3 {
    #[inline]
    pub unsafe fn AllowFrom_InState_Module_3(value: Tagged_InState_Module_3) -> bool {
        if !Module::IsStateIn_3(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        Is_SourceTextModule_70d9(value)
    }
}

impl CastTraits_48ef {
    #[inline]
    pub unsafe fn AllowFrom_SourceTextModule(value: Tagged_SourceTextModule) -> bool {
        if !Module::IsStateIn_2_3_4_5_6_7(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        true
    }
}

impl CastTraits_d760 {
    #[inline]
    pub unsafe fn AllowFrom_SourceTextModule(value: Tagged_SourceTextModule) -> bool {
        if !Module::IsStateIn_1_2_3_5_6_7(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        true
    }
}

impl CastTraits_InState_SourceTextModule_1_2 {
    #[inline]
    pub unsafe fn AllowFrom_InState_Module_1_2(value: Tagged_InState_Module_1_2) -> bool {
        if !Module::IsStateIn_1_2(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        Is_SourceTextModule_d7d5(value)
    }

    #[inline]
    pub unsafe fn AllowFrom_e0af(value: Tagged_d7e1) -> bool {
        if !Module::IsStateIn_1_2(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        true
    }
}

impl CastTraits_InState_SourceTextModule_1 {
    #[inline]
    pub unsafe fn AllowFrom_InState_Module_1(value: Tagged_InState_Module_1) -> bool {
        if !Module::IsStateIn_1(Module::status(value.op_arrow() as *const Module)) {
            return false;
        }
        Is_SourceTextModule_ad1a(value)
    }
}

impl CastTraits_bae5 {
    #[inline]
    pub unsafe fn AllowFrom_Module(value: Tagged_Module) -> bool {
        if !Module::IsStateIn_1_2_3_5_6_7(Module::status(value.op_arrow())) {
            return false;
        }
        Is_SyntheticModule_Module(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSModuleNamespace {
    pub base: JSSpecialObject,
    pub module_: TaggedMember_Module,
}

// In-object fields. These indices represent both the in-object field index,
// as well as the descriptor index.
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
        (size_of::<Self>() + (kTaggedSize * JSModuleNamespace::kInObjectFieldCount as i32) as usize) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptOrModule {
    pub base: Struct,
    pub resource_name_: TaggedMember_Object,
    pub host_defined_options_: TaggedMember_FixedArray,
}
