// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/pending-optimization-table.cc, src/codegen/pending-optimization-table.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread_LocalIsolate};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_Object, DirectHandle_SharedFunctionInfo, Handle_ObjectHashTable,
    direct_handle_BytecodeWrapper_Tagged_BytecodeWrapper_Isolate_ptr_140,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140,
    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_LocalIsolate_ptr_145, handle_ObjectHashTable,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{Cast_ObjectHashTable_Object_Tagged, Cast_ObjectHashTable_ab7a};
use crate::src::objects::hash_table::{HashTable_ObjectHashTable_132a, ObjectHashTableBase_ObjectHashTable_cadf};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::tagged::{Tagged_JSFunction, Tagged_Object, Tagged_SharedFunctionInfo};
use crate::src::roots::roots::ReadOnlyRoots;

impl ManualOptimizationTable {
    pub unsafe fn MarkFunctionForManualOptimization(
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
        is_compiled_scope: *mut IsCompiledScope,
    ) {
        let shared_info = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let mut table: Handle_ObjectHashTable =
            if IsUndefined(Heap::functions_marked_for_manual_optimization(Isolate::heap(isolate))) {
                HashTable_ObjectHashTable_132a::New_Isolate(
                    isolate,
                    1,
                    allocation_type::kYoung,
                    USE_DEFAULT_MINIMUM_CAPACITY,
                )
            } else {
                handle_ObjectHashTable(
                    Cast_ObjectHashTable_Object_Tagged(
                        Heap::functions_marked_for_manual_optimization(Isolate::heap(isolate)),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            };
        // We want to keep the function's BytecodeArray alive as bytecode flushing
        // may otherwise delete it. However, we can't directly store a reference to
        // the BytecodeArray inside the hash table as the BytecodeArray lives in
        // trusted space (outside of the main pointer compression cage) when the
        // sandbox is enabled. So instead, we reference the BytecodeArray's
        // in-sandbox wrapper object.
        table = ObjectHashTableBase_ObjectHashTable_cadf::Put(
            isolate,
            table,
            DirectHandle_Object::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(shared_info),
            DirectHandle_Object::new_BytecodeWrapper(
                direct_handle_BytecodeWrapper_Tagged_BytecodeWrapper_Isolate_ptr_140(
                    BytecodeArray::wrapper(
                        SharedFunctionInfo::GetBytecodeArray_Isolate(
                            shared_info.op_arrow().op_arrow().op_arrow(),
                            isolate,
                        )
                        .op_arrow(),
                    ),
                    isolate,
                ),
            ),
        );
        Heap::SetFunctionsMarkedForManualOptimization(
            Isolate::heap(isolate),
            Tagged_Object::new_TaggedImpl_1_usize(table.op_deref().base.base),
        );
    }

    pub unsafe fn IsMarkedForManualOptimization(isolate: *mut Isolate, function: Tagged_JSFunction) -> bool {
        let table = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Heap::functions_marked_for_manual_optimization(Isolate::heap(isolate)),
            isolate,
        );
        let entry = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            if IsUndefined(table.op_deref()) {
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
                )
            } else {
                ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                    Cast_ObjectHashTable_ab7a(table, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow()
                        as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                    DirectHandle_Object::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(
                        direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                            JSFunction::shared(function.op_arrow()),
                            isolate,
                        ),
                    ),
                )
            },
            isolate,
        );
        !IsTheHole(entry.op_deref())
    }

    pub unsafe fn MarkFunctionForDisabledEagerInlining(isolate: *mut Isolate, function: DirectHandle_JSFunction) {
        let _guard = rt::scoped(MutexGuard::new(Isolate::shared_function_info_access(isolate)));
        let shared_info = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let mut table: Handle_ObjectHashTable =
            if IsUndefined(Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap(isolate))) {
                HashTable_ObjectHashTable_132a::New_Isolate(
                    isolate,
                    1,
                    allocation_type::kYoung,
                    USE_DEFAULT_MINIMUM_CAPACITY,
                )
            } else {
                handle_ObjectHashTable(
                    Cast_ObjectHashTable_Object_Tagged(
                        Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap(isolate)),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            };
        table = ObjectHashTableBase_ObjectHashTable_cadf::Put(
            isolate,
            table,
            DirectHandle_Object::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(shared_info),
            DirectHandle_Object::new_True(FactoryBase_Factory::true_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        );
        Heap::SetFunctionsMarkedForDisabledEagerInlining(
            Isolate::heap(isolate),
            Tagged_Object::new_TaggedImpl_1_usize(table.op_deref().base.base),
        );
    }

    pub unsafe fn IsMarkedForDisabledEagerInlining(
        isolate: *mut LocalIsolate,
        function: Tagged_SharedFunctionInfo,
    ) -> bool {
        if !(*v8_flags.p()).allow_natives_syntax.to_bool() {
            return false;
        }
        let mut mutex_guard = rt::room!(MutexGuardIfOffThread_LocalIsolate);
        MutexGuardIfOffThread_LocalIsolate::ctor(
            &raw mut mutex_guard,
            LocalIsolate::shared_function_info_access(isolate),
            isolate,
        );
        let _mutex_guard = rt::guard(&raw mut mutex_guard);
        let table = Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap(
            LocalIsolate::GetMainThreadIsolateUnsafe(isolate),
        ));
        if IsUndefined(table) {
            return false;
        }
        let entry = ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
            Cast_ObjectHashTable_Object_Tagged(table, SourceLocation::CurrentIfDebug()).op_arrow()
                as *mut ObjectHashTableBase_ObjectHashTable_cadf,
            DirectHandle_Object::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(
                direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_LocalIsolate_ptr_145(function, isolate),
            ),
        );
        !IsTheHole(entry)
    }
}

// This class adds the functionality to properly test the optimized code. This
// is only for use in tests. All these functions should only be called when
// testing_d8_flag_for_tests is set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualOptimizationTable {
    pub _empty: u8,
}
