// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/synthetic-module-inl.h, src/objects/synthetic-module.cc, src/objects/synthetic-module.h

use crate::include::v8_callbacks::module_import_phase;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_internal::kSyntheticModuleTag;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137};
use crate::include::v8_promise::Promise;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::message_template::message_template;
use crate::src::copies::common::globals::FUNCTION_CAST_fn;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_InState_SyntheticModule_1, DirectHandle_InState_SyntheticModule_3, Handle,
    Handle_InState_SyntheticModule_1, direct_handle_Object,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::{ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape};
use crate::src::objects::heap_object::{IsCell, IsJSPromise};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::module::{Module, Module_InState_SyntheticModule_1_2_3_5_6_7, internal_Module_InState_25c13};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined_Tagged_HeapObject};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_JSPromise_Undefined, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    TaggedMember_FixedArray, TaggedMember_Foreign, TaggedMember_Object, TaggedMember_String_,
};

impl SyntheticModule {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn name(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).name_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_name(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).name_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn export_names(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).export_names_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_export_names(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).export_names_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn evaluation_steps(this: *const Self) -> internal_Tagged_c3d49<Foreign, Tagged_HeapObject> {
        (*this).evaluation_steps_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_evaluation_steps(
        this: *mut Self,
        value: internal_Tagged_c3d49<Foreign, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Foreign::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).evaluation_steps_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn host_defined_options(this: *const Self) -> Tagged_Object {
        (*this).host_defined_options_.internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn set_host_defined_options(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(
            &raw mut (*this).host_defined_options_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// Set module's exported value for the specified export_name to the specified
    /// export_value.  An error will be thrown if export_name is not one
    /// of the export_names that were supplied during module construction.
    /// Returns Just(true) on success, Nothing<bool>() if an error was thrown.
    /// Implements SetSyntheticModuleBinding:
    /// https://heycam.github.io/webidl/#setsyntheticmoduleexport
    pub unsafe fn SetExport(
        isolate: *mut Isolate,
        module: DirectHandle<Self>,
        export_name: DirectHandle<String_>,
        export_value: DirectHandle<Object>,
    ) -> Maybe<bool> {
        let exports = DirectHandle::<ObjectHashTable>::internal_new_T_Isolate_ptr_439a9(
            Module::exports(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module),
            isolate,
        );
        let export_object = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<String_>(export_name),
            ),
            isolate,
        );
        if !IsCell(export_object.internal_op_deref_const_1a7e3()) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewReferenceError_MessageTemplate_T_1091_d8bc3::<String_>(
                        Isolate::factory(isolate),
                        message_template::kModuleExportUndefined,
                        export_name,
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
        // Spec step 2: Set the mutable binding of export_name to export_value
        Cell::set_value(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(
                export_object.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            export_value.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// The following redundant method should be deleted when the deprecated
    /// version of v8::SetSyntheticModuleExport is removed.  It differs from
    /// SetExport in that it crashes rather than throwing an error if the caller
    /// attempts to set an export_name that was not present during construction of
    /// the module.
    pub unsafe fn SetExportStrict(
        isolate: *mut Isolate,
        module: DirectHandle<Self>,
        export_name: DirectHandle<String_>,
        export_value: DirectHandle<Object>,
    ) {
        let exports = DirectHandle::<ObjectHashTable>::internal_new_T_Isolate_ptr_439a9(
            Module::exports(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module),
            isolate,
        );
        let export_object = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<String_>(export_name),
            ),
            isolate,
        );
        rt::check!(IsCell(export_object.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsCell(*export_object)");
        let set_export_result = Self::SetExport(isolate, module, export_name, export_value);
        rt::check!(
            Maybe::<bool>::v8_FromJust_const_fc48b(&raw const set_export_result),
            V8_Fatal,
            c"set_export_result.FromJust()"
        );
    }

    /// Implements Synthetic Module Record's ResolveExport concrete method:
    /// https://heycam.github.io/webidl/#smr-resolveexport
    pub unsafe fn ResolveExport(
        isolate: *mut Isolate,
        module: DirectHandle<Module_InState_SyntheticModule_1_2_3_5_6_7>,
        module_specifier: DirectHandle<String_>,
        export_name: DirectHandle<String_>,
        mut loc: MessageLocation,
        must_resolve: bool,
    ) -> MaybeHandle<Cell> {
        let object = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                Module::exports(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module)
                    .op_arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<String_>(export_name),
            ),
            isolate,
        );
        if IsCell(object.internal_op_deref_const_2e33d()) {
            return MaybeHandle::<Cell>::new_T_39::<Cell>(internal_Cast_T_SourceLocation_520_d4b93::<Object, Cell>(
                object,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        if !must_resolve {
            return MaybeHandle::<Cell>::new_NullMaybeHandleType(kNullMaybeHandle);
        }
        Isolate::ThrowAt(
            isolate,
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewSyntaxError_d5f4(
                Isolate::factory(isolate),
                message_template::kUnresolvableExport,
                module_specifier,
                export_name,
            )),
            &raw mut loc,
        );
        MaybeHandle::<Cell>::new_NullMaybeHandleType(kNullMaybeHandle)
    }

    /// Implements Synthetic Module Record's Instantiate concrete method :
    /// https://heycam.github.io/webidl/#smr-instantiate
    pub unsafe fn PrepareInstantiate(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SyntheticModule_1,
        context: Local<Context>,
    ) -> bool {
        let mut exports = Handle::<ObjectHashTable>::internal_new_T_Isolate_ptr_8d6f3(
            Module::exports(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Module),
            isolate,
        );
        let export_names = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::export_names(module.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self),
            isolate,
        );
        // Spec step 7: For each export_name in module->export_names...
        let export_names_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            export_names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..export_names_len {
            // Spec step 7.1: Create a new mutable binding for export_name.
            // Spec step 7.2: Initialize the new mutable binding to undefined.
            let cell = DirectHandle::<Cell>::internal_new_T_674_f08ef(Factory::NewCell(Isolate::factory(isolate)));
            let name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        export_names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            rt::check!(IsTheHole(ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(exports.internal_op_arrow_const_e867b().op_arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>, DirectHandle::<Object>::new_T_669::<String_>(name))), V8_Fatal, c"IsTheHole(exports->Lookup(name))");
            exports = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
                isolate,
                exports,
                DirectHandle::<Object>::new_T_669::<String_>(name),
                DirectHandle::<Object>::new_T_669::<Cell>(cell),
            );
        }
        internal_Module_InState_25c13::<Self, 1>::internal_set_exports_Tagged_ObjectHashTable_WriteBarrierMode_dd9fc(
            module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            exports.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        true
    }

    /// Second step of module instantiation.  No real work to do for SyntheticModule
    /// as there are no imports or indirect exports to resolve;
    /// just update status.
    pub unsafe fn FinishInstantiate(isolate: *mut Isolate, module: Handle_InState_SyntheticModule_1) -> bool {
        let linked = Module::internal_TransitionStatus_T_221_8309b::<Self, 1, 3>(module);
        // Ensure that if the namespace binding was created it is not empty.
        if !IsUndefined_Tagged_HeapObject(
            Module::module_namespace(linked.internal_op_arrow_const_e867b().op_arrow() as *const Module).base,
        ) {
            Module::GetModuleNamespace(
                isolate,
                Handle::<Module>::new_T_172::<internal_Module_InState_25c13<Self, 3>>(linked),
                module_import_phase::kEvaluation,
            );
        }
        true
    }

    /// Implements Synthetic Module Record's Evaluate concrete method:
    /// https://heycam.github.io/webidl/#smr-evaluate
    /// The callback may have been created through the deprecated
    /// v8::Module::LegacySyntheticModuleEvaluationSteps overload, in which case it
    /// actually returns a v8::MaybeLocal<v8::Value> and is called here through a
    /// mismatching signature. Both return types are pointer-sized, trivially
    /// copyable handle wrappers, so this is safe in practice, but it does trip
    /// CFI's and UBSan's indirect call checks.
    /// TODO(https://crbug.com/545375591): Remove DISABLE_CFI_ICALL once the
    /// deprecated overload is gone.
    pub unsafe fn Evaluate(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SyntheticModule_3,
    ) -> MaybeDirectHandle<JSPromise> {
        // Module::Evaluate returns the top-level capability of an already evaluated
        // or errored synthetic module.
        let evaluating = Module::internal_TransitionStatus_T_221_5caa1::<3, 4>(module);
        let evaluation_steps = FUNCTION_CAST_fn(Foreign::foreign_address::<{ kSyntheticModuleTag }>(
            Self::evaluation_steps(evaluating.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self)
                .op_arrow(),
        ));
        // Deliberately received as a v8::Local<v8::Value>: the deprecated callback
        // signature only promises a Promise, it doesn't guarantee one.
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Promise>::v8_ToLocal_T_const_756_be117::<Value>(
            &rt::known(evaluation_steps)(
                rt::same_bytes(Utils::ToLocal_Handle_NativeContext(Isolate::native_context(isolate))),
                rt::same_bytes(Utils::ToLocal_DirectHandle_Module(DirectHandle::<Module>::new_T_669::<
                    internal_Module_InState_25c13<Self, 4>,
                >(evaluating))),
            ),
            &raw mut result,
        ) {
            Module::RecordError::<Self, 4>(
                isolate,
                evaluating,
                direct_handle_Object(Isolate::exception(isolate), isolate),
            );
            return MaybeDirectHandle::<JSPromise>::new();
        }
        let result_from_callback =
            Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const result) as *const Data, false);
        rt::check!(
            IsJSPromise(result_from_callback.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"IsJSPromise(*result_from_callback)"
        );
        let capability = internal_Cast_T_SourceLocation_520_cef79::<Object, JSPromise>(
            result_from_callback,
            SourceLocation::CurrentIfDebug(),
        );
        // The API contract is that the evaluation steps return a resolved promise on
        // success; the module's capability must settle with its status.
        let evaluated = Module::internal_TransitionStatus_T_221_5caa1::<4, 6>(evaluating);
        Module::set_top_level_capability(
            evaluated.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Module,
            Tagged_Union_JSPromise_Undefined::internal_new_T_674_418ab::<JSPromise>(
                capability.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::<JSPromise>::new_T_259::<JSPromise>(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntheticModule {
    pub base: Module,
    pub name_: TaggedMember_String_,
    pub export_names_: TaggedMember_FixedArray,
    pub evaluation_steps_: TaggedMember_Foreign,
    pub host_defined_options_: TaggedMember_Object,
}
