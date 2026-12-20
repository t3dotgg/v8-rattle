// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/pending-optimization-table.cc, src/codegen/pending-optimization-table.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{LocalIsolate, MutexGuardIfOffThread_LocalIsolate};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, Handle, direct_handle_T_LocalIsolate_ptr_145, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::hash_table::{
    HashTable, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape, internal_kMaxCapacity_4b0f4,
    kElementsStartIndex, kEntrySize,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::True;
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined};
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;

impl ManualOptimizationTable {
    /// This function should be called before we mark the function for
    /// optimization. It should be called when |function| is already compiled and
    /// has a feedback vector allocated, and it blocks heuristic optimization.
    ///
    /// This also holds on to the bytecode strongly, preventing the bytecode from
    /// being flushed.
    pub unsafe fn MarkFunctionForManualOptimization(
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        is_compiled_scope: *mut IsCompiledScope,
    ) {
        let shared_info = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let mut table: Handle<ObjectHashTable> =
            if IsUndefined(Heap::functions_marked_for_manual_optimization(Isolate::heap(isolate))) {
                HashTable::<ObjectHashTable, ObjectHashTableShape>::New::<
                    { internal_kMaxCapacity_4b0f4 },
                    { kEntrySize },
                    { kElementsStartIndex },
                >(isolate, 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY)
            } else {
                internal_handle_T_Isolate_ptr_72_3c72b::<ObjectHashTable>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<ObjectHashTable>(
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
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
            isolate,
            table,
            DirectHandle::<Object>::new_T_669::<SharedFunctionInfo>(shared_info),
            DirectHandle::<Object>::new_T_669::<BytecodeWrapper>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                BytecodeWrapper,
            >(
                BytecodeArray::wrapper(
                    SharedFunctionInfo::GetBytecodeArray_Isolate(
                        shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        isolate,
                    )
                    .op_arrow(),
                ),
                isolate,
            )),
        );
        Heap::SetFunctionsMarkedForManualOptimization(
            Isolate::heap(isolate),
            Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base),
        );
    }

    /// Returns true if MarkFunctionForManualOptimization was called with this
    /// function.
    pub unsafe fn IsMarkedForManualOptimization(
        isolate: *mut Isolate,
        function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) -> bool {
        let table = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Heap::functions_marked_for_manual_optimization(Isolate::heap(isolate)),
            isolate,
        );
        let entry = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            if IsUndefined(table.internal_op_deref_const_1a7e3()) {
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
                )
            } else {
                ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                    internal_Cast_T_SourceLocation_520_cef79::<Object, ObjectHashTable>(
                        table,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                    DirectHandle::<Object>::new_T_669::<SharedFunctionInfo>(
                        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                            JSFunction::shared(function.op_arrow()),
                            isolate,
                        ),
                    ),
                )
            },
            isolate,
        );
        !IsTheHole(entry.internal_op_deref_const_1a7e3())
    }

    /// Mark a function to disable eager inlining for it in optimizing compilers.
    pub unsafe fn MarkFunctionForDisabledEagerInlining(isolate: *mut Isolate, function: DirectHandle<JSFunction>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(Isolate::shared_function_info_access(isolate)));
        let shared_info = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let mut table: Handle<ObjectHashTable> =
            if IsUndefined(Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap(isolate))) {
                HashTable::<ObjectHashTable, ObjectHashTableShape>::New::<
                    { internal_kMaxCapacity_4b0f4 },
                    { kEntrySize },
                    { kElementsStartIndex },
                >(isolate, 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY)
            } else {
                internal_handle_T_Isolate_ptr_72_3c72b::<ObjectHashTable>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<ObjectHashTable>(
                        Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap(isolate)),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            };
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
            isolate,
            table,
            DirectHandle::<Object>::new_T_669::<SharedFunctionInfo>(shared_info),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<True>(
                FactoryBase::<Factory>::internal_true_value_175bd(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        );
        Heap::SetFunctionsMarkedForDisabledEagerInlining(
            Isolate::heap(isolate),
            Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_a21ff().base.base),
        );
    }

    /// Returns true if MarkFunctionForDisabledEagerInlining was called with this
    /// function.
    pub unsafe fn IsMarkedForDisabledEagerInlining(
        isolate: *mut LocalIsolate,
        function: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        if !(*v8_flags.p()).allow_natives_syntax.to_bool() {
            return false;
        }
        rt::local!(mutex_guard, MutexGuardIfOffThread_LocalIsolate);
        MutexGuardIfOffThread_LocalIsolate::ctor(
            mutex_guard,
            LocalIsolate::shared_function_info_access(isolate),
            isolate,
        );
        let _mutex_guard = rt::guard(mutex_guard);
        let table = Heap::functions_marked_for_disabled_eager_inlining(Isolate::heap(
            LocalIsolate::GetMainThreadIsolateUnsafe(isolate),
        ));
        if IsUndefined(table) {
            return false;
        }
        let entry =
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<ObjectHashTable>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<SharedFunctionInfo>(direct_handle_T_LocalIsolate_ptr_145::<
                    SharedFunctionInfo,
                >(function, isolate)),
            );
        !IsTheHole(entry)
    }
}

/// This class adds the functionality to properly test the optimized code. This
/// is only for use in tests. All these functions should only be called when
/// testing_d8_flag_for_tests is set.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualOptimizationTable {
    pub _empty: u8,
}
