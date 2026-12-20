// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-serialization.cc, src/wasm/wasm-serialization.h

use crate::include::v8_internal::{MB, kNullAddress};
use crate::include::v8_platform::{JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, Platform, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_u32_ptr_Lambda;
use crate::lib::__atomic::atomic::{__atomic_base_bool_0, __atomic_base_u32_0, atomic_bool};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::shared_ptr::{
    op_eq_WasmModule, shared_ptr_NativeModule, shared_ptr_WasmModule, shared_ptr_const_WasmModule,
};
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::source_location::{__Cr_source_location___impl_value_925b7, source_location};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::enum_set::EnumSet_WasmDetectedFeature_usize;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::Use;
use crate::src::base::memory::{
    ReadUnalignedValue_ExecutionTier, ReadUnalignedValue_Kind, ReadUnalignedValue_i32, ReadUnalignedValue_u32,
    ReadUnalignedValue_u8, ReadUnalignedValue_usize, WriteUnalignedValue_ExecutionTier, WriteUnalignedValue_Kind,
    WriteUnalignedValue_i32, WriteUnalignedValue_u32, WriteUnalignedValue_u8, WriteUnalignedValue_usize,
};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_vector::SmallVector_u8_32;
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8};
use crate::src::base::vector::{
    VectorOf_SmallVector_u8_32_ref, VectorOf_Vector_const_WellKnownImport_ref, VectorOf_vector_UnpublishedWasmCode_ref,
    VectorOf_vector_i32_ref, Vector_const_WasmCode_ptr, Vector_const_WellKnownImport, Vector_const_i32,
    Vector_const_i8, Vector_const_u8, Vector_u8, base_VectorOf_string_ref_string_ref_256_1bdf2,
    base_VectorOf_vector_WasmCode_ptr_ref_vector_WasmCode_ptr_ref_256_7d734,
    base_VectorOf_vector_WellKnownImport_ref_vector_WellKnownImport_ref_256_04229,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache_void_ptr;
use crate::src::codegen::reloc_info::{
    RelocInfo, RelocIterator, RelocIteratorBase_RelocInfo, RelocIteratorBase_WritableRelocInfo, SKIP_ICACHE_FLUSH,
    WritableRelocInfo, WritableRelocIterator,
};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, thread_isolation_jit_allocation_type};
use crate::src::common::globals::{WasmCodePointer, kUInt32Size};
use crate::src::copies::base::logging::CmpLEImpl_u32_usize;
use crate::src::copies::base::macros::RoundUp_64_u32;
use crate::src::copies::lib::__algorithm::lower_bound::lower_bound_const_u32_ptr_usize_Lambda;
use crate::src::copies::lib::__iterator::access::{begin_const_u32_1000, begin_u32_1000, end_const_u32_1000, end_u32_1000};
use crate::src::copies::lib::__iterator::move_iterator::make_move_iterator_fca9;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_DeserializationUnit_ptr, __wrap_iter_const_u8_ptr};
use crate::src::copies::lib::__memory::allocator::allocator_u8;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, make_unique_febf, unique_ptr_AssumptionsJournal, unique_ptr_WasmCode,
    unique_ptr_const_u8_array,
};
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4, endl_i8_char_traits_i8,
    op_shl_StdoutStream_usize_0,
};
use crate::src::copies::lib::__utility::pair::{make_pair_u32_ref_u32_ref, pair_3604, pair_Vector_u8_JumpTablesRef};
use crate::src::copies::lib::__vector::vector::{
    vector_DeserializationUnit, vector_TypeDefinition, vector_UnpublishedWasmCode, vector_WasmCode_ptr,
    vector_WellKnownImport, vector_i32, vector_u8,
};
use crate::src::copies::lib::queue::queue_vector_DeserializationUnit;
use crate::src::copies::lib::span::span_const_u8;
use crate::src::copies::lib::tuple::{
    tie_Vector_u8_JumpTablesRef, tie_eb29, tuple_Vector_u8_ref_JumpTablesRef_ref, tuple_d4c2,
};
use crate::src::copies::lib::unordered_map::{unordered_map_dce0, unordered_map_u32_u32};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_991b;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValues, v8_flags};
use crate::src::handles::handles::DirectHandle_NativeContext;
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Map, MaybeDirectHandle_WasmModuleObject};
use crate::src::init::v8::V8;
use crate::src::runtime::runtime::Runtime;
use crate::src::snapshot::snapshot_data::SerializedData_kMagicNumber_;
use crate::src::trap_handler::trap_handler::IsTrapHandlerEnabled;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::version::Version;
use crate::src::wasm::compilation_environment::CompilationState;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::module_compiler::PublishDetectedFeatures;
use crate::src::wasm::module_decoder::{DecodeWasmModule_Isolate_ptr, decoding_method};
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex};
use crate::src::wasm::wasm_code_manager::{
    NativeModule, NativeModule_JumpTablesRef, UnpublishedWasmCode, UnpublishedWasmCode_kNoAssumptions, WasmCode,
    WasmCodeManager, WasmCodeRefScope, WasmCode_Kind,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{IsWasmCodegenAllowed, WasmModule, declared_function_index};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::Result__shared_ptr_WasmModule;
use crate::src::wasm::wasm_tier::{ExecutionTier, execution_tier};
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_WasmCodePointer_5673;

pub const kLazyFunction: u8 = 2;

pub static kLazyFunction_: rt::Const<u8> = rt::Const::new(kLazyFunction);

pub const kEagerFunction: u8 = 3;

pub static kEagerFunction_: rt::Const<u8> = rt::Const::new(kEagerFunction);

pub const kTurboFanFunction: u8 = 4;

pub static kTurboFanFunction_: rt::Const<u8> = rt::Const::new(kTurboFanFunction);

// TODO(bbudge) Try to unify the various implementations of readers and writers
// in Wasm, e.g. StreamProcessor and ZoneBuffer, with these.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Writer {
    pub start_: *mut u8,
    pub end_: *mut u8,
    pub pos_: *mut u8,
}

impl Writer {
    #[inline]
    pub unsafe fn new(buffer: Vector_u8) -> Self {
        Self { start_: buffer.begin(), end_: buffer.end(), pos_: buffer.begin() }
    }

    #[inline]
    pub unsafe fn current_location(this: *const Self) -> *mut u8 { (*this).pos_ }

    #[inline]
    pub unsafe fn current_size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).pos_) as usize }

    #[inline]
    pub unsafe fn current_buffer(this: *const Self) -> Vector_u8 {
        Vector_u8::new_u8_ptr(Self::current_location(this), Self::current_size(this))
    }

    #[inline]
    pub unsafe fn Write_i32(this: *mut Self, value: *const i32) {
        WriteUnalignedValue_i32(Self::current_location(this) as usize, *value);
        (*this).pos_ = (*this).pos_.add(size_of::<i32>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                                    t_1.live(),
                                    c"wrote: ".as_ptr() as *const [i8; 8],
                                ),
                                *value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<i32>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn Write_u8(this: *mut Self, value: *const u8) {
        WriteUnalignedValue_u8(Self::current_location(this) as usize, *value);
        (*this).pos_ = (*this).pos_.add(size_of::<u8>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                                    t_1.live(),
                                    c"wrote: ".as_ptr() as *const [i8; 8],
                                ),
                                *value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<u8>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn Write_u32(this: *mut Self, value: *const u32) {
        WriteUnalignedValue_u32(Self::current_location(this) as usize, *value);
        (*this).pos_ = (*this).pos_.add(size_of::<u32>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                                    t_1.live(),
                                    c"wrote: ".as_ptr() as *const [i8; 8],
                                ),
                                *value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<u32>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn Write_usize(this: *mut Self, value: *const usize) {
        WriteUnalignedValue_usize(Self::current_location(this) as usize, *value);
        (*this).pos_ = (*this).pos_.add(size_of::<usize>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                                    t_1.live(),
                                    c"wrote: ".as_ptr() as *const [i8; 8],
                                ),
                                *value,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<usize>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn Write_ExecutionTier(this: *mut Self, value: *const ExecutionTier) {
        WriteUnalignedValue_ExecutionTier(Self::current_location(this) as usize, *value);
        (*this).pos_ = (*this).pos_.add(size_of::<ExecutionTier>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                                    t_1.live(),
                                    c"wrote: ".as_ptr() as *const [i8; 8],
                                ),
                                *value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<ExecutionTier>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn Write_Kind(this: *mut Self, value: *const WasmCode_Kind) {
        WriteUnalignedValue_Kind(Self::current_location(this) as usize, *value);
        (*this).pos_ = (*this).pos_.add(size_of::<WasmCode_Kind>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                                    t_1.live(),
                                    c"wrote: ".as_ptr() as *const [i8; 8],
                                ),
                                *value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<WasmCode_Kind>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn WriteVector_const_i8(this: *mut Self, v: Vector_const_i8) {
        let bytes = Vector_const_u8::base_cast_const_i8_Vector_const_i8_189_3c959(v);
        if !bytes.empty() {
            rt::memcpy(
                Self::current_location(this) as *mut rt::c_void,
                bytes.begin() as *const rt::c_void,
                bytes.size(),
            );
            (*this).pos_ = (*this).pos_.add(bytes.size());
        }
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                        op_shl_StdoutStream_usize_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80(
                                op_shl_StdoutStream_usize_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                        t_1.live(),
                                        c"wrote vector of ".as_ptr() as *const [i8; 17],
                                    ),
                                    v.size(),
                                ),
                                c" elements (total size ".as_ptr() as *const [i8; 23],
                            ),
                            bytes.size(),
                        ),
                        c" bytes)".as_ptr() as *const [i8; 8],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn WriteVector_const_u8(this: *mut Self, v: Vector_const_u8) {
        let bytes = Vector_const_u8::cast_const_u8(v);
        if !bytes.empty() {
            rt::memcpy(
                Self::current_location(this) as *mut rt::c_void,
                bytes.begin() as *const rt::c_void,
                bytes.size(),
            );
            (*this).pos_ = (*this).pos_.add(bytes.size());
        }
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                        op_shl_StdoutStream_usize_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80(
                                op_shl_StdoutStream_usize_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                        t_1.live(),
                                        c"wrote vector of ".as_ptr() as *const [i8; 17],
                                    ),
                                    v.size(),
                                ),
                                c" elements (total size ".as_ptr() as *const [i8; 23],
                            ),
                            bytes.size(),
                        ),
                        c" bytes)".as_ptr() as *const [i8; 8],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn WriteVector_const_WellKnownImport(this: *mut Self, v: Vector_const_WellKnownImport) {
        let bytes = Vector_const_u8::cast_const_WellKnownImport(v);
        if !bytes.empty() {
            rt::memcpy(
                Self::current_location(this) as *mut rt::c_void,
                bytes.begin() as *const rt::c_void,
                bytes.size(),
            );
            (*this).pos_ = (*this).pos_.add(bytes.size());
        }
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_6a92d(
                        op_shl_StdoutStream_usize_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2eb80(
                                op_shl_StdoutStream_usize_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                        t_1.live(),
                                        c"wrote vector of ".as_ptr() as *const [i8; 17],
                                    ),
                                    v.size(),
                                ),
                                c" elements (total size ".as_ptr() as *const [i8; 23],
                            ),
                            bytes.size(),
                        ),
                        c" bytes)".as_ptr() as *const [i8; 8],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
    }

    #[inline]
    pub unsafe fn Skip(this: *mut Self, size: usize) { (*this).pos_ = (*this).pos_.add(size); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reader {
    pub start_: *const u8,
    pub end_: *const u8,
    pub pos_: *const u8,
}

impl Reader {
    #[inline]
    pub unsafe fn new(buffer: Vector_const_u8) -> Self {
        Self { start_: buffer.begin(), end_: buffer.end(), pos_: buffer.begin() }
    }

    #[inline]
    pub unsafe fn current_location(this: *const Self) -> *const u8 { (*this).pos_ }

    #[inline]
    pub unsafe fn current_size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).pos_) as usize }

    #[inline]
    pub unsafe fn Read_i32(this: *mut Self) -> i32 {
        let value = ReadUnalignedValue_i32(Self::current_location(this) as usize);
        (*this).pos_ = (*this).pos_.add(size_of::<i32>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(
                                    t_1.live(),
                                    c"read: ".as_ptr() as *const [i8; 7],
                                ),
                                value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<i32>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        value
    }

    #[inline]
    pub unsafe fn Read_u8(this: *mut Self) -> u8 {
        let value = ReadUnalignedValue_u8(Self::current_location(this) as usize);
        (*this).pos_ = (*this).pos_.add(size_of::<u8>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(
                                    t_1.live(),
                                    c"read: ".as_ptr() as *const [i8; 7],
                                ),
                                value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<u8>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        value
    }

    #[inline]
    pub unsafe fn Read_u32(this: *mut Self) -> u32 {
        let value = ReadUnalignedValue_u32(Self::current_location(this) as usize);
        (*this).pos_ = (*this).pos_.add(size_of::<u32>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(
                                    t_1.live(),
                                    c"read: ".as_ptr() as *const [i8; 7],
                                ),
                                value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<u32>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        value
    }

    #[inline]
    pub unsafe fn Read_usize(this: *mut Self) -> usize {
        let value = ReadUnalignedValue_usize(Self::current_location(this) as usize);
        (*this).pos_ = (*this).pos_.add(size_of::<usize>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(
                                    t_1.live(),
                                    c"read: ".as_ptr() as *const [i8; 7],
                                ),
                                value,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<usize>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        value
    }

    #[inline]
    pub unsafe fn Read_ExecutionTier(this: *mut Self) -> ExecutionTier {
        let value = ReadUnalignedValue_ExecutionTier(Self::current_location(this) as usize);
        (*this).pos_ = (*this).pos_.add(size_of::<ExecutionTier>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(
                                    t_1.live(),
                                    c"read: ".as_ptr() as *const [i8; 7],
                                ),
                                value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<ExecutionTier>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        value
    }

    #[inline]
    pub unsafe fn Read_Kind(this: *mut Self) -> WasmCode_Kind {
        let value = ReadUnalignedValue_Kind(Self::current_location(this) as usize);
        (*this).pos_ = (*this).pos_.add(size_of::<WasmCode_Kind>());
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_usize_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_704e4(
                            op_shl_StdoutStream_usize_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(
                                    t_1.live(),
                                    c"read: ".as_ptr() as *const [i8; 7],
                                ),
                                value as usize,
                            ),
                            c" sized: ".as_ptr() as *const [i8; 9],
                        ),
                        size_of::<WasmCode_Kind>(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        value
    }

    #[inline]
    pub unsafe fn ReadVector_const_u8(this: *mut Self, size: usize) -> Vector_const_u8 {
        let bytes = Vector_const_u8::new_u8_ptr((*this).pos_, size.wrapping_mul(size_of::<u8>()));
        (*this).pos_ = (*this).pos_.add(size.wrapping_mul(size_of::<u8>()));
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                        op_shl_StdoutStream_usize_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8(
                                op_shl_StdoutStream_usize_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4(
                                        op_shl_StdoutStream_usize_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(
                                                t_1.live(),
                                                c"read vector of ".as_ptr() as *const [i8; 16],
                                            ),
                                            size,
                                        ),
                                        c" elements of size ".as_ptr() as *const [i8; 19],
                                    ),
                                    size_of::<u8>(),
                                ),
                                c" (total size ".as_ptr() as *const [i8; 14],
                            ),
                            size.wrapping_mul(size_of::<u8>()),
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        Vector_const_u8::cast_const_u8(bytes)
    }

    #[inline]
    pub unsafe fn ReadVector_u8(this: *mut Self, size: usize) -> Vector_const_u8 {
        let bytes = Vector_const_u8::new_u8_ptr((*this).pos_, size.wrapping_mul(size_of::<u8>()));
        (*this).pos_ = (*this).pos_.add(size.wrapping_mul(size_of::<u8>()));
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                        op_shl_StdoutStream_usize_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8(
                                op_shl_StdoutStream_usize_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4(
                                        op_shl_StdoutStream_usize_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(
                                                t_1.live(),
                                                c"read vector of ".as_ptr() as *const [i8; 16],
                                            ),
                                            size,
                                        ),
                                        c" elements of size ".as_ptr() as *const [i8; 19],
                                    ),
                                    size_of::<u8>(),
                                ),
                                c" (total size ".as_ptr() as *const [i8; 14],
                            ),
                            size.wrapping_mul(size_of::<u8>()),
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        Vector_const_u8::cast_const_u8(bytes)
    }

    #[inline]
    pub unsafe fn ReadVector_WellKnownImport(this: *mut Self, size: usize) -> Vector_const_WellKnownImport {
        let bytes = Vector_const_u8::new_u8_ptr((*this).pos_, size.wrapping_mul(size_of::<WellKnownImport>()));
        (*this).pos_ = (*this).pos_.add(size.wrapping_mul(size_of::<WellKnownImport>()));
        if FlagValues::trace_wasm_serialization.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                        op_shl_StdoutStream_usize_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_5d8c8(
                                op_shl_StdoutStream_usize_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c80f4(
                                        op_shl_StdoutStream_usize_0(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_377fb(
                                                t_1.live(),
                                                c"read vector of ".as_ptr() as *const [i8; 16],
                                            ),
                                            size,
                                        ),
                                        c" elements of size ".as_ptr() as *const [i8; 19],
                                    ),
                                    size_of::<WellKnownImport>(),
                                ),
                                c" (total size ".as_ptr() as *const [i8; 14],
                            ),
                            size.wrapping_mul(size_of::<WellKnownImport>()),
                        ),
                        c")".as_ptr() as *const [i8; 2],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        Vector_const_WellKnownImport::cast_const_u8(bytes)
    }
}

pub unsafe fn MeasureHeader(compile_imports: *const CompileTimeImports) -> usize {
    ((5 * kUInt32Size) as usize + size_of::<i32>() + size_of::<u32>())
        .wrapping_add(string::size(CompileTimeImports::constants_module_const(compile_imports)))
}

pub unsafe fn WriteHeader(
    writer: *mut Writer,
    enabled_features: WasmEnabledFeatures,
    compile_imports: *const CompileTimeImports,
) {
    Writer::Write_u32(writer, SerializedData_kMagicNumber_.p());
    Writer::Write_u32(writer, &Version::Hash());
    Writer::Write_u32(writer, &CpuFeatures::SupportedFeatures().ToIntegral());
    Writer::Write_u32(writer, &FlagList::Hash());
    // Code compiled for the trap handler relies on it for bounds and null checks,
    // and embedders enable the trap handler independently of the flags, so its
    // state is stored in the most significant bit of the enabled features.
    let kTrapHandlerBit: u32 = 1 << 31;
    let mut features = enabled_features.base.ToIntegral() as u32;
    if IsTrapHandlerEnabled() {
        features |= kTrapHandlerBit;
    }
    Writer::Write_u32(writer, &raw const features);
    Writer::Write_i32(writer, &CompileTimeImports::flags(compile_imports).ToIntegral());
    let constants_module: *const string = CompileTimeImports::constants_module_const(compile_imports);
    Writer::Write_u32(writer, &(string::size(constants_module) as u32));
    Writer::WriteVector_const_i8(writer, base_VectorOf_string_ref_string_ref_256_1bdf2(constants_module));
}

// On Intel, call sites are encoded as a displacement. For linking and for
// serialization/deserialization, we want to store/retrieve a tag (the function
// index). On Intel, that means accessing the raw displacement.
// On ARM64, call sites are encoded as either a literal load or a direct branch.
// Other platforms simply require accessing the target address.
pub unsafe fn SetWasmCalleeTag(rinfo: *mut WritableRelocInfo, tag: u32) {
    WriteUnalignedValue_u32(RelocInfo::target_address_address(rinfo as *mut RelocInfo), tag);
}

pub unsafe fn GetWasmCalleeTag(rinfo: *mut RelocInfo) -> u32 {
    ReadUnalignedValue_u32(RelocInfo::target_address_address(rinfo))
}

pub const kCodeHeaderSize: usize = size_of::<u8>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<i32>()
    + size_of::<WasmCode_Kind>()
    + size_of::<ExecutionTier>();

// A List of all isolate-independent external references. This is used to create
// a tag from the Address of an external reference and vice versa.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceList {
    pub external_reference_by_tag_: [usize; 1000],
    pub tags_ordered_by_address_: [u32; 1000],
}

impl ExternalReferenceList {
    #[inline]
    pub unsafe fn tag_from_address(this: *const Self, ext_ref_address: usize) -> u32 {
        let tag_addr_less_than = ExternalReferenceList_tag_from_address_Lambda { this_: this };
        let it = lower_bound_const_u32_ptr_usize_Lambda(
            begin_const_u32_1000(&raw const (*this).tags_ordered_by_address_),
            end_const_u32_1000(&raw const (*this).tags_ordered_by_address_),
            &raw const ext_ref_address,
            tag_addr_less_than,
        );
        let tag = *it;
        tag
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceList_tag_from_address_Lambda {
    pub this_: *const ExternalReferenceList,
}

impl ExternalReferenceList_tag_from_address_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, tag: u32, searched_addr: usize) -> bool {
        *(&raw const (*(*this).this_).external_reference_by_tag_ as *const usize).offset(tag as isize) < searched_addr
    }
}

impl ExternalReferenceList {
    #[inline]
    pub unsafe fn address_from_tag(this: *const Self, tag: u32) -> usize {
        *(&raw const (*this).external_reference_by_tag_ as *const usize).offset(tag as isize)
    }

    #[inline]
    pub unsafe fn Get() -> *const Self {
        if ExternalReferenceList_Get_list_guard.begin() {
            Self::ctor(ExternalReferenceList_Get_list.p());
            ExternalReferenceList_Get_list_guard.end();
        }
        ExternalReferenceList_Get_list.p()
    }
}

pub static ExternalReferenceList_Get_list: rt::Global<ExternalReferenceList> = rt::Global::zeroed();

pub static ExternalReferenceList_Get_list_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ExternalReferenceList {
    // Private constructor. There will only be a single instance of this object.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).external_reference_by_tag_ = [
            ExternalReference::address(&ExternalReference::abort_with_reason()),
            ExternalReference::address(&ExternalReference::abort_with_sandbox_violation()),
            ExternalReference::address(&ExternalReference::address_of_log_or_trace_osr()),
            ExternalReference::address(&ExternalReference::address_of_builtin_subclassing_flag()),
            ExternalReference::address(&ExternalReference::address_of_double_abs_constant()),
            ExternalReference::address(&ExternalReference::address_of_double_neg_constant()),
            ExternalReference::address(&ExternalReference::address_of_enable_experimental_regexp_engine()),
            ExternalReference::address(&ExternalReference::address_of_fp16_abs_constant()),
            ExternalReference::address(&ExternalReference::address_of_fp16_neg_constant()),
            ExternalReference::address(&ExternalReference::address_of_float_abs_constant()),
            ExternalReference::address(&ExternalReference::address_of_float_neg_constant()),
            ExternalReference::address(&ExternalReference::address_of_log10_offset_table()),
            ExternalReference::address(&ExternalReference::address_of_min_int()),
            ExternalReference::address(&ExternalReference::address_of_js_pr_3883_flag()),
            ExternalReference::address(&ExternalReference::address_of_mock_arraybuffer_allocator_flag()),
            ExternalReference::address(&ExternalReference::address_of_one_half()),
            ExternalReference::address(&ExternalReference::address_of_runtime_stats_flag()),
            ExternalReference::address(&ExternalReference::address_of_the_hole_nan()),
            ExternalReference::address(&ExternalReference::address_of_track_array_buffer_views_flag()),
            ExternalReference::address(&ExternalReference::address_of_uint32_bias()),
            ExternalReference::address(&ExternalReference::allocate_and_initialize_young_external_pointer_table_entry()),
            ExternalReference::address(&ExternalReference::baseline_pc_for_next_executed_bytecode()),
            ExternalReference::address(&ExternalReference::bytecode_size_table_address()),
            ExternalReference::address(&ExternalReference::check_object_type()),
            ExternalReference::address(&ExternalReference::compute_integer_hash()),
            ExternalReference::address(&ExternalReference::compute_output_frames_function()),
            ExternalReference::address(&ExternalReference::copy_fast_number_jsarray_elements_to_typed_array()),
            ExternalReference::address(&ExternalReference::copy_typed_array_elements_slice()),
            ExternalReference::address(&ExternalReference::copy_typed_array_elements_to_typed_array()),
            ExternalReference::address(&ExternalReference::cpu_features()),
            ExternalReference::address(&ExternalReference::debug_break_at_entry_function()),
            ExternalReference::address(&ExternalReference::debug_get_coverage_info_function()),
            ExternalReference::address(&ExternalReference::delete_handle_scope_extensions()),
            ExternalReference::address(&ExternalReference::ephemeron_key_write_barrier_function()),
            ExternalReference::address(&ExternalReference::get_date_field_function()),
            ExternalReference::address(&ExternalReference::get_or_create_hash_raw()),
            ExternalReference::address(&ExternalReference::gsab_byte_length()),
            ExternalReference::address(&ExternalReference::ieee754_fp64_to_fp16_raw_bits()),
            ExternalReference::address(&ExternalReference::ieee754_fp64_raw_bits_to_fp16_raw_bits_for_32bit_arch()),
            ExternalReference::address(&ExternalReference::ieee754_fp16_raw_bits_to_fp32_raw_bits()),
            ExternalReference::address(&ExternalReference::ieee754_acos_function()),
            ExternalReference::address(&ExternalReference::ieee754_acosh_function()),
            ExternalReference::address(&ExternalReference::ieee754_asin_function()),
            ExternalReference::address(&ExternalReference::ieee754_asinh_function()),
            ExternalReference::address(&ExternalReference::ieee754_atan_function()),
            ExternalReference::address(&ExternalReference::ieee754_atan2_function()),
            ExternalReference::address(&ExternalReference::ieee754_atanh_function()),
            ExternalReference::address(&ExternalReference::ieee754_cbrt_function()),
            ExternalReference::address(&ExternalReference::ieee754_cos_function()),
            ExternalReference::address(&ExternalReference::ieee754_cosh_function()),
            ExternalReference::address(&ExternalReference::ieee754_exp_function()),
            ExternalReference::address(&ExternalReference::ieee754_expm1_function()),
            ExternalReference::address(&ExternalReference::ieee754_log_function()),
            ExternalReference::address(&ExternalReference::ieee754_log10_function()),
            ExternalReference::address(&ExternalReference::ieee754_log1p_function()),
            ExternalReference::address(&ExternalReference::ieee754_log2_function()),
            ExternalReference::address(&ExternalReference::ieee754_pow_function()),
            ExternalReference::address(&ExternalReference::ieee754_sin_function()),
            ExternalReference::address(&ExternalReference::ieee754_sinh_function()),
            ExternalReference::address(&ExternalReference::ieee754_tan_function()),
            ExternalReference::address(&ExternalReference::ieee754_tanh_function()),
            ExternalReference::address(&ExternalReference::insert_remembered_set_function()),
            ExternalReference::address(&ExternalReference::invalidate_prototype_chains_function()),
            ExternalReference::address(&ExternalReference::invoke_accessor_getter_callback()),
            ExternalReference::address(&ExternalReference::invoke_named_interceptor_getter_callback()),
            ExternalReference::address(&ExternalReference::invoke_named_interceptor_setter_callback()),
            ExternalReference::address(&ExternalReference::invoke_function_callback_generic()),
            ExternalReference::address(&ExternalReference::invoke_function_callback_optimized()),
            ExternalReference::address(&ExternalReference::jsarray_array_join_concat_to_sequential_string()),
            ExternalReference::address(&ExternalReference::jsreceiver_create_identity_hash()),
            ExternalReference::address(&ExternalReference::libc_memchr_function()),
            ExternalReference::address(&ExternalReference::libc_memcpy_function()),
            ExternalReference::address(&ExternalReference::libc_memmove_function()),
            ExternalReference::address(&ExternalReference::libc_memset_function()),
            ExternalReference::address(&ExternalReference::relaxed_memcpy_function()),
            ExternalReference::address(&ExternalReference::relaxed_memmove_function()),
            ExternalReference::address(&ExternalReference::mod_two_doubles_operation()),
            ExternalReference::address(&ExternalReference::mutable_big_int_absolute_add_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_absolute_sub_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_absolute_mul_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_absolute_div_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_absolute_mod_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_bitwise_and_pp_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_bitwise_and_nn_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_bitwise_and_pn_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_bitwise_or_pp_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_bitwise_or_nn_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_bitwise_or_pn_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_bitwise_xor_pp_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_bitwise_xor_nn_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_bitwise_xor_pn_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_left_shift_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::big_int_right_shift_result_length_function()),
            ExternalReference::address(&ExternalReference::mutable_big_int_right_shift_and_canonicalize_function()),
            ExternalReference::address(&ExternalReference::new_deoptimizer_function()),
            ExternalReference::address(&ExternalReference::orderedhashmap_gethash_raw()),
            ExternalReference::address(&ExternalReference::printf_function()),
            ExternalReference::address(&ExternalReference::initialize_and_maybe_refill_math_random()),
            ExternalReference::address(&ExternalReference::search_string_raw_one_one()),
            ExternalReference::address(&ExternalReference::search_string_raw_one_two()),
            ExternalReference::address(&ExternalReference::search_string_raw_two_one()),
            ExternalReference::address(&ExternalReference::search_string_raw_two_two()),
            ExternalReference::address(&ExternalReference::string_write_to_flat_one_byte()),
            ExternalReference::address(&ExternalReference::string_write_to_flat_two_byte()),
            ExternalReference::address(&ExternalReference::additive_safe_int_feedback_flag()),
            ExternalReference::address(&ExternalReference::external_one_byte_string_get_chars()),
            ExternalReference::address(&ExternalReference::external_two_byte_string_get_chars()),
            ExternalReference::address(&ExternalReference::smi_lexicographic_compare_function()),
            ExternalReference::address(&ExternalReference::string_to_array_index_function()),
            ExternalReference::address(&ExternalReference::array_indexof_includes_smi_or_object()),
            ExternalReference::address(&ExternalReference::array_indexof_includes_double()),
            ExternalReference::address(&ExternalReference::has_unpaired_surrogate()),
            ExternalReference::address(&ExternalReference::replace_unpaired_surrogates()),
            ExternalReference::address(&ExternalReference::try_string_to_index_or_lookup_existing()),
            ExternalReference::address(&ExternalReference::verify_skipped_trusted_write_barrier()),
            ExternalReference::address(&ExternalReference::verify_skipped_write_barrier()),
            ExternalReference::address(&ExternalReference::wasm_start_stack()),
            ExternalReference::address(&ExternalReference::wasm_suspender_has_js_frames()),
            ExternalReference::address(&ExternalReference::wasm_suspend_stack()),
            ExternalReference::address(&ExternalReference::wasm_resume_jspi_stack()),
            ExternalReference::address(&ExternalReference::wasm_resume_wasmfx_stack()),
            ExternalReference::address(&ExternalReference::wasm_suspend_wasmfx_stack()),
            ExternalReference::address(&ExternalReference::wasm_switch_wasmfx_stack()),
            ExternalReference::address(&ExternalReference::wasm_return_jspi_stack()),
            ExternalReference::address(&ExternalReference::wasm_return_wasmfx_stack()),
            ExternalReference::address(&ExternalReference::wasm_retire_stack()),
            ExternalReference::address(&ExternalReference::wasmfx_set_wasm_code()),
            ExternalReference::address(&ExternalReference::wasm_cont_bind()),
            ExternalReference::address(&ExternalReference::wasm_switch_to_the_central_stack()),
            ExternalReference::address(&ExternalReference::wasm_switch_from_the_central_stack()),
            ExternalReference::address(&ExternalReference::wasm_switch_to_the_central_stack_for_js()),
            ExternalReference::address(&ExternalReference::wasm_switch_from_the_central_stack_for_js()),
            ExternalReference::address(&ExternalReference::wasm_code_pointer_table()),
            ExternalReference::address(&ExternalReference::wasm_grow_stack()),
            ExternalReference::address(&ExternalReference::wasm_shrink_stack()),
            ExternalReference::address(&ExternalReference::wasm_f32_ceil()),
            ExternalReference::address(&ExternalReference::wasm_f32_floor()),
            ExternalReference::address(&ExternalReference::wasm_f32_nearest_int()),
            ExternalReference::address(&ExternalReference::wasm_f32_trunc()),
            ExternalReference::address(&ExternalReference::wasm_f64_ceil()),
            ExternalReference::address(&ExternalReference::wasm_f64_floor()),
            ExternalReference::address(&ExternalReference::wasm_f64_nearest_int()),
            ExternalReference::address(&ExternalReference::wasm_f64_trunc()),
            ExternalReference::address(&ExternalReference::wasm_float32_to_int64()),
            ExternalReference::address(&ExternalReference::wasm_float32_to_uint64()),
            ExternalReference::address(&ExternalReference::wasm_float32_to_int64_sat()),
            ExternalReference::address(&ExternalReference::wasm_float32_to_uint64_sat()),
            ExternalReference::address(&ExternalReference::wasm_float64_pow()),
            ExternalReference::address(&ExternalReference::wasm_float64_to_int64()),
            ExternalReference::address(&ExternalReference::wasm_float64_to_uint64()),
            ExternalReference::address(&ExternalReference::wasm_float64_to_int64_sat()),
            ExternalReference::address(&ExternalReference::wasm_float64_to_uint64_sat()),
            ExternalReference::address(&ExternalReference::wasm_float16_to_float32()),
            ExternalReference::address(&ExternalReference::wasm_float32_to_float16()),
            ExternalReference::address(&ExternalReference::wasm_int64_to_float32()),
            ExternalReference::address(&ExternalReference::wasm_int64_to_float64()),
            ExternalReference::address(&ExternalReference::wasm_uint64_to_float32()),
            ExternalReference::address(&ExternalReference::wasm_uint64_to_float64()),
            ExternalReference::address(&ExternalReference::wasm_word32_ctz()),
            ExternalReference::address(&ExternalReference::wasm_word32_popcnt()),
            ExternalReference::address(&ExternalReference::wasm_word32_rol()),
            ExternalReference::address(&ExternalReference::wasm_word32_ror()),
            ExternalReference::address(&ExternalReference::wasm_word64_rol()),
            ExternalReference::address(&ExternalReference::wasm_word64_ror()),
            ExternalReference::address(&ExternalReference::wasm_int128_add()),
            ExternalReference::address(&ExternalReference::wasm_int128_sub()),
            ExternalReference::address(&ExternalReference::wasm_int64_mul_wide_s()),
            ExternalReference::address(&ExternalReference::wasm_int64_mul_wide_u()),
            ExternalReference::address(&ExternalReference::wasm_word64_ctz()),
            ExternalReference::address(&ExternalReference::wasm_word64_popcnt()),
            ExternalReference::address(&ExternalReference::wasm_f64x2_ceil()),
            ExternalReference::address(&ExternalReference::wasm_f64x2_floor()),
            ExternalReference::address(&ExternalReference::wasm_f64x2_trunc()),
            ExternalReference::address(&ExternalReference::wasm_f64x2_nearest_int()),
            ExternalReference::address(&ExternalReference::wasm_f32x4_ceil()),
            ExternalReference::address(&ExternalReference::wasm_f32x4_floor()),
            ExternalReference::address(&ExternalReference::wasm_f32x4_trunc()),
            ExternalReference::address(&ExternalReference::wasm_f32x4_nearest_int()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_abs()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_neg()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_sqrt()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_ceil()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_floor()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_trunc()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_nearest_int()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_eq()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_ne()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_lt()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_le()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_add()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_sub()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_mul()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_div()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_min()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_max()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_pmin()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_pmax()),
            ExternalReference::address(&ExternalReference::wasm_i16x8_sconvert_f16x8()),
            ExternalReference::address(&ExternalReference::wasm_i16x8_uconvert_f16x8()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_sconvert_i16x8()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_uconvert_i16x8()),
            ExternalReference::address(&ExternalReference::wasm_f32x4_promote_low_f16x8()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_demote_f32x4_zero()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_demote_f64x2_zero()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_qfma()),
            ExternalReference::address(&ExternalReference::wasm_f16x8_qfms()),
            ExternalReference::address(&ExternalReference::wasm_data_drop()),
            ExternalReference::address(&ExternalReference::wasm_memory_init()),
            ExternalReference::address(&ExternalReference::wasm_memory_copy()),
            ExternalReference::address(&ExternalReference::wasm_memory_fill()),
            ExternalReference::address(&ExternalReference::wasm_array_copy()),
            ExternalReference::address(&ExternalReference::wasm_array_fill()),
            ExternalReference::address(&ExternalReference::wasm_string_to_f64()),
            ExternalReference::address(&ExternalReference::wasm_atomic_notify()),
            ExternalReference::address(&ExternalReference::wasm_waitqueue_notify()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyCompile()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyExceptionGetArg()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyExceptionIs()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyExceptionGetStack()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyGlobalGetValue()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyGlobalSetValue()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyGlobalValueOf()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyInstanceGetExports()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyInstantiate()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyMemoryMapDescriptor()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyMemoryGetBuffer()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyMemoryGrow()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyMemoryMapDescriptorMap()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyMemoryMapDescriptorUnmap()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyMemoryToFixedLengthBuffer()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyMemoryToResizableBuffer()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyModuleCustomSections()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyModuleExports()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyModuleImports()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyTableGet()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyTableGetLength()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyTableGrow()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyTableSet()),
            ExternalReference::address(&ExternalReference::wasm_WebAssemblyValidate()),
            ExternalReference::address(&ExternalReference::address_of_wasm_i8x16_swizzle_mask()),
            ExternalReference::address(&ExternalReference::address_of_wasm_i8x16_popcnt_mask()),
            ExternalReference::address(&ExternalReference::address_of_wasm_i8x16_splat_0x01()),
            ExternalReference::address(&ExternalReference::address_of_wasm_i8x16_splat_0x0f()),
            ExternalReference::address(&ExternalReference::address_of_wasm_i8x16_splat_0x33()),
            ExternalReference::address(&ExternalReference::address_of_wasm_i8x16_splat_0x55()),
            ExternalReference::address(&ExternalReference::address_of_wasm_i16x8_splat_0x0001()),
            ExternalReference::address(&ExternalReference::address_of_wasm_f64x2_convert_low_i32x4_u_int_mask()),
            ExternalReference::address(&ExternalReference::supports_simd_128_address()),
            ExternalReference::address(&ExternalReference::address_of_wasm_double_2_power_52()),
            ExternalReference::address(&ExternalReference::address_of_wasm_int32_max_as_double()),
            ExternalReference::address(&ExternalReference::address_of_wasm_uint32_max_as_double()),
            ExternalReference::address(&ExternalReference::address_of_wasm_int32_overflow_as_float()),
            ExternalReference::address(&ExternalReference::address_of_wasm_i32x8_int32_overflow_as_float()),
            ExternalReference::address(&ExternalReference::supports_cetss_address()),
            ExternalReference::address(&ExternalReference::write_barrier_marking_from_code_function()),
            ExternalReference::address(&ExternalReference::write_barrier_trusted_pointer_marking_from_code_function()),
            ExternalReference::address(&ExternalReference::write_barrier_shared_marking_from_code_function()),
            ExternalReference::address(&ExternalReference::shared_barrier_from_code_function()),
            ExternalReference::address(&ExternalReference::call_enqueue_microtask_function()),
            ExternalReference::address(&ExternalReference::call_enter_context_function()),
            ExternalReference::address(&ExternalReference::int64_mul_high_function()),
            ExternalReference::address(&ExternalReference::atomic_pair_load_function()),
            ExternalReference::address(&ExternalReference::atomic_pair_store_function()),
            ExternalReference::address(&ExternalReference::atomic_pair_add_function()),
            ExternalReference::address(&ExternalReference::atomic_pair_sub_function()),
            ExternalReference::address(&ExternalReference::atomic_pair_and_function()),
            ExternalReference::address(&ExternalReference::atomic_pair_or_function()),
            ExternalReference::address(&ExternalReference::atomic_pair_xor_function()),
            ExternalReference::address(&ExternalReference::atomic_pair_exchange_function()),
            ExternalReference::address(&ExternalReference::atomic_pair_compare_exchange_function()),
            ExternalReference::address(&ExternalReference::re_case_insensitive_compare_unicode()),
            ExternalReference::address(&ExternalReference::re_case_insensitive_compare_non_unicode()),
            ExternalReference::address(&ExternalReference::re_is_character_in_range_array()),
            ExternalReference::address(&ExternalReference::re_check_stack_guard_state()),
            ExternalReference::address(&ExternalReference::re_grow_stack()),
            ExternalReference::address(&ExternalReference::re_word_character_map()),
            ExternalReference::address(&ExternalReference::re_match_for_call_from_js()),
            ExternalReference::address(&ExternalReference::re_experimental_match_for_call_from_js()),
            ExternalReference::address(&ExternalReference::re_atom_exec_raw()),
            ExternalReference::address(&ExternalReference::re_split_cache_enter()),
            ExternalReference::address(&ExternalReference::allocate_regexp_result_vector()),
            ExternalReference::address(&ExternalReference::free_regexp_result_vector()),
            ExternalReference::address(&ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_shifts()),
            ExternalReference::address(&ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_sizes()),
            ExternalReference::address(&ExternalReference::allocate_buffer()),
            ExternalReference::address(&ExternalReference::compare_operation_feedback_transition_table()),
            ExternalReference::address(&ExternalReference::compare_operation_feedback_encode_table()),
            ExternalReference::address(&ExternalReference::binary_operation_feedback_transition_table()),
            ExternalReference::address(&ExternalReference::binary_operation_feedback_encode_table()),
            ExternalReference::address(&ExternalReference::intl_convert_one_byte_to_lower()),
            ExternalReference::address(&ExternalReference::intl_to_latin1_lower_table()),
            ExternalReference::address(&ExternalReference::intl_ascii_collation_weights_l1()),
            ExternalReference::address(&ExternalReference::intl_ascii_collation_weights_l3()),
            ExternalReference::address(&ExternalReference::sandbox_base_address()),
            ExternalReference::address(&ExternalReference::sandbox_end_address()),
            ExternalReference::address(&ExternalReference::sandboxed_mode_pkey_mask_address()),
            ExternalReference::address(&ExternalReference::empty_backing_store_buffer()),
            ExternalReference::address(&ExternalReference::memory_chunk_metadata_table_address()),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugBreakOnBytecode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadLookupSlotForCall)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArrayIncludes_Slow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArrayIndexOf)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArrayIsArray)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArraySpeciesConstructor)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGrowArrayElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsArray)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewArray)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNormalizeElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTransitionElementsKind)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTransitionElementsKindWithKind)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsLoad64)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsStore64)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsAdd)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsAnd)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsCompareExchange)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsExchange)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsNumWaitersForTesting)),
            ExternalReference::address(&ExternalReference::Create(
                Runtime::kAtomicsNumUnresolvedAsyncPromisesForTesting,
            )),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsOr)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsSub)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAtomicsXor)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetAllowAtomicsWait)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBigIntCompareToNumber)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBigIntCompareToString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBigIntEqualToBigInt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBigIntEqualToNumber)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBigIntEqualToString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBigIntExponentiate)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBigIntToNumber)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBigIntUnaryOp)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kToBigInt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kToBigIntConvertNumber)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowConstructorNonCallableError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowNotSuperConstructor)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowStaticPrototypeError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowSuperAlreadyCalledError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowSuperNotCalled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowUnsupportedSuperError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineClass)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadFromSuper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadKeyedFromSuper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreKeyedToSuper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreToSuper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kMapGrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kMapShrink)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOrderedHashSetGrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetGrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetShrink)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOrderedHashSetShrink)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTheHole)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWeakCollectionDelete)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWeakCollectionSet)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOrderedHashMapGrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCompileOptimizedOSR)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCompileOptimizedOSRFromMaglev)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCompileOptimizedOSRFromMaglevInlined)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLogOrTraceOptimizedOSREntry)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCompileLazy)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kInstallBaselineCode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kInstallSFICode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNotifyDeoptimized)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObserveNode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kResolvePossiblyDirectEval)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kVerifyType)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCheckTurboshaftTypeOf)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPatchCompareOpBaselineCode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPatchCompareOpBaselineCodeAndThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPatchBinopBaselineCode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPatchBinopBaselineCodeAndThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPatchUnaryOpBaselineCode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPatchUnaryOpBaselineCodeAndThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFunctionLogNextExecution)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOptimizeMaglevEager)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStartMaglevOptimizeJob)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOptimizeTurbofanEager)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStartTurbofanOptimizeJob)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kMarkLazyDeoptimizedOrFlushed)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDateCurrentTime)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kClearStepping)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCollectGarbage)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugAsyncFunctionSuspended)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugBreakAtEntry)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugCollectCoverage)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugGetLoadedScriptIds)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugOnFunctionCall)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrepareStepInSuspendedGenerator)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPromiseThen)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugToggleBlockCoverage)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugTogglePreciseCoverage)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFunctionGetInferredName)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetBreakLocations)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetGeneratorScopeCount)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetGeneratorScopeDetails)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHandleDebuggerStatement)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsBreakOnException)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIterableForEach)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kProfileCreateSnapshotDataBlob)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kScheduleBreak)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kScriptLocationFromLine2)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetGeneratorScopeVariableValue)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIncBlockCounter)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kForInEnumerate)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kForInHasProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCall)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFunctionGetScriptSource)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFunctionGetScriptId)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFunctionGetScriptSourcePosition)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFunctionGetSourceCode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFunctionIsAPIFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAsyncFunctionAwait)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAsyncFunctionEnter)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAsyncFunctionReject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAsyncFunctionResolve)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAsyncGeneratorAwait)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAsyncGeneratorReject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAsyncGeneratorResolve)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAsyncGeneratorYieldWithAwait)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreateJSGeneratorObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGeneratorClose)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGeneratorGetFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGeneratorGetResumeMode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kElementsTransitionAndStoreIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kKeyedLoadIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kKeyedStoreIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineKeyedOwnIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreInArrayLiteralIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineNamedOwnIC_Slow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kKeyedStoreIC_Slow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineKeyedOwnIC_Slow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadElementWithInterceptor)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadGlobalIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadGlobalIC_Slow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadIC_Miss_FromBaseline)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPatchLoadICUninitializedBaseline)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetStringLengthAndUpdateFeedback)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadNoFeedbackIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadWithReceiverIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadWithReceiverNoFeedbackIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadPropertyPastInterceptor)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreCallbackProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreGlobalIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreGlobalICNoFeedback_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreGlobalIC_Slow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineNamedOwnIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreInArrayLiteralIC_Slow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStorePropertyPastInterceptor)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCloneObjectIC_Slow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCloneObjectIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kKeyedHasIC_Miss)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasElementWithInterceptor)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectAssignTryFastcase)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowTargetNonFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowCalledNonCallable)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowConstructedNonConstructable)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowConstructorReturnedNonObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowInvalidStringLength)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowInvalidTypedArrayAlignment)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowIteratorError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowSpreadArgError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowIteratorResultNotAnObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowNoAccess)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowNotConstructor)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowPatternAssignmentNonCoercible)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowRangeError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowReferenceError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowAccessedUninitializedVariable)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kVarargStackOverflow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowStackOverflow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowSymbolAsyncIteratorInvalid)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowSymbolIteratorInvalid)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowThrowMethodMissing)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowTypeError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowTypeErrorIfStrict)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kReThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kReThrowWithMessage)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAccessCheck)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAllocateByteArray)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAllocateInYoungGeneration)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAllocateInOldGeneration)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAllocateInSharedHeap)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAllowDynamicFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreateAsyncFromSyncIterator)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreateListFromArrayLike)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDoubleToStringWithRadix)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFatalProcessOutOfMemoryInAllocateRaw)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFatalProcessOutOfMemoryInvalidArrayLength)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFatalInvalidSize)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetAndResetRuntimeCallStats)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetAndResetTurboProfilingData)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetTemplateObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIncrementUseCounter)),
            ExternalReference::address(&ExternalReference::Create(
                Runtime::kInvalidateStringWrapperToPrimitiveProtector,
            )),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBytecodeBudgetInterrupt_Ignition)),
            ExternalReference::address(&ExternalReference::Create(
                Runtime::kBytecodeBudgetInterruptWithStackCheck_Ignition,
            )),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBytecodeBudgetInterrupt_Sparkplug)),
            ExternalReference::address(&ExternalReference::Create(
                Runtime::kBytecodeBudgetInterruptWithStackCheck_Sparkplug,
            )),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBytecodeBudgetInterrupt_Maglev)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBytecodeBudgetLoopInterrupt_Maglev)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNotifyContextCellStateWillChange)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewReferenceError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewTypeError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOrdinaryHasInstance)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPropagateException)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kReportMessageFromMicrotask)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRunMicrotaskCallback)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPerformMicrotaskCheckpoint)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStackGuard)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHandleNoHeapWritesInterrupts)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStackGuardWithGap)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTerminateExecution)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTypeof)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kUnwindAndFindExceptionHandler)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAddLhsIsStringConstantInternalize)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAddRhsIsStringConstantInternalize)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFormatList)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFormatListToParts)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringToLowerCaseIntl)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringToLocaleLowerCase)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringToUpperCaseIntl)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreateArrayLiteral)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreateObjectLiteral)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetPrototypeProperties)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreateRegExpLiteral)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDynamicImportCall)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetImportMetaObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetModuleNamespace)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetModuleNamespaceExport)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArrayBufferMaxByteLength)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsSmi)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kMaxSmi)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNumberToStringSlow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFloat64ToStringSlow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringParseFloat)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringParseInt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringToNumber)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAddAsyncDisposableValue)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAddDictionaryProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAddDisposableValue)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAddPrivateBrand)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAllocateHeapNumber)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCompleteInobjectSlackTrackingForMap)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCopyDataProperties)),
            ExternalReference::address(&ExternalReference::Create(
                Runtime::kCopyDataPropertiesWithExcludedPropertiesOnStack,
            )),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreateDataProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreateIterResultObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIterableToListWithInterceptor)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCheckFastIterableToListPrototype)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreatePrivateAccessors)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineAccessorPropertyUnchecked)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineKeyedOwnPropertyInLiteral)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineGetterPropertyUnchecked)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineSetterPropertyUnchecked)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDeleteProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDisposeDisposableStack)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGeneratorYieldResult)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetDerivedMap)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetFunctionName)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetOwnPropertyDescriptorObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetOwnPropertyKeys)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetPrivateMember)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHandleExceptionsInDisposeDisposableStack)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFastPackedElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasInPrototypeChain)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasPrivateMember)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kInitializeDisposableStack)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kInternalSetPrototype)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsJSReceiver)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kJSReceiverPreventExtensionsDontThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kJSReceiverPreventExtensionsThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kJSReceiverGetPrototypeOf)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kJSReceiverSetPrototypeOfDontThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kJSReceiverSetPrototypeOfThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadPrivateGetter)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadPrivateSetter)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectCreate)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectEntries)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectEntriesSkipFastPath)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectGetOwnPropertyNames)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectGetOwnPropertyNamesTryFast)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectHasOwnProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasOwnConstDataProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectIsExtensible)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectKeys)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectValues)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kObjectValuesSkipFastPath)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOptimizeObjectForAddingMultipleProperties)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetDataProperties)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetFunctionName)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetKeyedProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDefineObjectOwnProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetNamedProperty)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetOwnPropertyIgnoreAttributes)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kShrinkNameDictionary)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kShrinkSwissNameDictionary)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kToFastProperties)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kToLength)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kToName)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kToNumber)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kToNumeric)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kToObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kToString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTryMigrateInstance)),
            ExternalReference::address(&ExternalReference::Create(
                Runtime::kTryMigrateInstanceAndMarkMapAsMigrationTarget,
            )),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetPrivateMember)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableAdd)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableAllocate)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableDelete)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableDetailsAt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableElementsCount)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableEquals)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableFindEntry)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableUpdate)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableValueAt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSwissTableKeyAt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAdd)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGreaterThan)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGreaterThanOrEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLessThan)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLessThanOrEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNotEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStrictEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStrictNotEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kReferenceEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kEnqueueMicrotask)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPromiseHookAfter)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPromiseHookBefore)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPromiseHookInit)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPromiseRejectEventFromStack)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPromiseRevokeReject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRejectPromise)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kResolvePromise)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kConstructSuppressedError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kConstructAggregateErrorHelper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kConstructInternalAggregateErrorHelper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCheckProxyGetSetTrapResult)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCheckProxyHasTrapResult)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCheckProxyDeleteTrapResult)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetPropertyWithReceiver)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsJSProxy)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kJSProxyGetHandler)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kJSProxyGetTarget)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetPropertyWithReceiver)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpBuildIndices)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpGrowRegExpMatchInfo)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpExecMultiple)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpInitializeAndCompile)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpMatchGlobalAtom)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpReplaceRT)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpSplit)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpStringFromFlags)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringReplaceNonGlobalRegExpWithFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringSplit)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpExec)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpExperimentalOneshotExec)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowConstAssignError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowUsingAssignError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowAwaitUsingAssignError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDeclareEvalFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDeclareEvalVar)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDeclareGlobals)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDeclareModuleExports)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDeleteLookupSlot)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadLookupSlot)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadLookupSlotInsideTypeof)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLoadLookupSlotForCall_Baseline)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewClosure)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewFunctionContext)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewRestParameter)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewSloppyArguments)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewStrictArguments)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPushBlockContext)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPushCatchContext)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPushWithContext)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreGlobalNoHoleCheckForReplLetOrConst)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreLookupSlot_Sloppy)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreLookupSlot_SloppyHoisting)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStoreLookupSlot_Strict)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kShadowRealmWrappedFunctionCreate)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kShadowRealmImportValue)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kShadowRealmThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFlattenString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetSubstitution)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kInternalizeString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringAdd)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringAdd_LhsIsStringConstant_Internalize)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringAdd_RhsIsStringConstant_Internalize)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringBuilderConcat)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringCharCodeAt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringCodePointAt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringCompare)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringEscapeQuotes)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringGreaterThan)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringGreaterThanOrEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringIsWellFormed)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringLastIndexOf)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringLessThan)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringLessThanOrEqual)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringMaxLength)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringReplaceOneCharWithString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringSubstring)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringToArray)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringToWellFormed)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreatePrivateNameSymbol)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreatePrivateBrandSymbol)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCreatePrivateSymbol)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSymbolDescriptiveString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSymbolIsPrivate)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAbort)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAbortCSADcheck)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAbortJS)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kActiveTierIsIgnition)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kActiveTierIsSparkplug)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kActiveTierIsMaglev)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kActiveTierIsTurbofan)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAllocateHeapNumberWithValue)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArrayBufferDetachForceWasm)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArrayIteratorProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArraySpeciesProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAssertNotPeeled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAssertPeeled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBaselineOsr)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBenchMaglev)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBenchTurbofan)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBigIntMaxBits)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBlockAt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kVerifyGetJSBuiltinState)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kClearFunctionFeedback)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kClearMegamorphicStubCache)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCompileBaseline)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCompleteInobjectSlackTracking)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kConstructConsString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kConstructDouble)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kConstructInternalizedString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kConstructSlicedString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kConstructThinString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kConsumeCodeCache)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCurrentFrameIsTurbofan)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrint)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrintCppHeapPointerTable)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrintCppHeapPointerTableFilterTag)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrintExternalPointerTable)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrintExternalPointerTableFilterTag)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrintGeneric)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrintFloat)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrintPtr)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugPrintWord)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugTrace)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugTraceMinimal)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDeoptimizeFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDisableEagerInlining)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDisableOptimizationFinalization)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDisallowCodegenFromStrings)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDisassembleFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kEnableCodeLoggingForTesting)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kEnsureFeedbackVectorForFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFinalizeOptimization)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kForceFlush)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kMajorGCForCompilerTesting)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetAbstractModuleSource)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetBytecode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kExhaustInterruptBudget)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetCallable)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetCodeCache)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetFeedback)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetFunctionForCurrentFrame)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetInitializerFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetOptimizationStatus)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetUndetectable)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetWeakCollectionSize)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGlobalPrint)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasCowElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasDictionaryElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasDoubleElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasElementsInALargeObjectSpace)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFastElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFastProperties)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedBigInt64Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedBigUint64Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedFloat16Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedFloat32Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedFloat64Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedInt16Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedInt32Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedInt8Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedUint16Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedUint32Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedUint8ClampedElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasFixedUint8Elements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasHoleyElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasObjectElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasPackedElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasSloppyArgumentsElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasSmiElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasSmiOrObjectElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHaveSameMap)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHeapObjectVerify)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kICsAreEnabled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kInLargeObjectSpace)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kInstallBytecode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kInYoungGeneration)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIs64Bit)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsAtomicsWaitAllowed)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsBeingInterpreted)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsConcatSpreadableProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsConcurrentRecompilationSupported)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsDictPropertyConstTrackingEnabled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsEfficiencyModeEnabled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsInPlaceInternalizableString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsInternalizedString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringToCString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringUtf8Value)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsUndefinedDoubleEnabled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsMaglevEnabled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsSameHeapObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsSharedString)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsInWritableSharedSpace)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsSparkplugEnabled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsTurbofanEnabled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsWasmTieringPredictable)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kMapIteratorProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNeverOptimizeFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNewRegExpWithBacktrackLimit)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNoElementsProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kNotifyContextDisposed)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetPriorityBestEffort)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetPriorityUserVisible)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetPriorityUserBlocking)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOptimizeMaglevOnNextCall)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOptimizeFunctionOnNextCall)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kOptimizeOsr)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPrepareFunctionForOptimization)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPrintWithNameForAssert)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kPromiseSpeciesProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegExpSpeciesProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegexpHasBytecode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegexpHasNativeCode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegexpIsUnmodified)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegexpQuickCheckRejects)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRegexpTypeTag)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kResume)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRunningInSimulator)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kRuntimeEvaluateREPL)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kScheduleGCInStackCheck)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSerializeDeserializeNow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetAllocationTimeout)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetDispatchTableGCInterval)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetBatterySaverMode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetForceSlowPath)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetIteratorProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSharedGC)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kShareObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSimulateNewspaceFull)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringIsFlat)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringIsOneByteRepresentation)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringIteratorProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kStringWrapperToPrimitiveProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSystemBreak)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTakeHeapSnapshot)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTraceEnter)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTraceExit)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTurbofanStaticAssert)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kAssertEscapeAnalysisElided)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTypedArraySpeciesProtector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWaitForBackgroundOptimization)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWaitUntilBlocked)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDeoptimizeNow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kLeakHole)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetHoleNaNLower)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetHoleNaNUpper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetHoleNaN)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetUndefinedNaN)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArrayBufferDetach)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kArrayBufferSetDetachKey)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGrowableSharedArrayBufferByteLength)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTypedArrayCopyElements)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTypedArrayGetBuffer)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTypedArraySet)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTypedArraySortFast)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowWasmJSPISuspendError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowWasmFXSuspendError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowWasmError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kThrowWasmStackOverflow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmI32AtomicWait)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmI64AtomicWait)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmManagedObjectWait32)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmManagedObjectWait64)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmManagedObjectWaitRef)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmWaitqueueNew)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmMemoryGrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStackGuard)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStackGuardLoop)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmReThrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmThrowJSTypeError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmThrowTypeError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmThrowRangeError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmThrowDataViewTypeError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmThrowDataViewDetachedError)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmRefFunc)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmInternalFunctionCreateExternal)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmFunctionTableGet)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmFunctionTableSet)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTableInit)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTableCopy)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTableGrow)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTableFill)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmJSToWasmObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmWasmToJSObject)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmExternConvertAny)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmCompileLazy)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmAllocateFeedbackVector)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmLiftoffDeoptFinish)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTierUpJSToWasmWrapper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsWasmExternalFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kTierUpWasmToJSWrapper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTriggerTierUp)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmDebugBreak)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmAllocateDescriptorStruct)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmArrayCopy)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmArrayNewSegment)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmArrayInitSegment)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmAllocateSuspender)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmSuspended)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmAllocateContinuation)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kClearWasmSuspenderResumeField)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmCastToSpecialPrimitiveArray)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringAdd_NoMapCheck_Shared)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringNewSegmentWtf8)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringNewWtf8)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringNewWtf8Array)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringNewWtf16)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringNewWtf16Array)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringConst)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringMeasureUtf8)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringMeasureWtf8)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringEncodeWtf8)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringEncodeWtf16)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringEncodeWtf8Array)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringToUtf8Array)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringAsWtf8)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringViewWtf8Encode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringViewWtf8Slice)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringFromCodePoint)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStringHash)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmSubstring)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmSubstringShared)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmConfigureAllPrototypes)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmConfigureAllPrototypesOpt)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDebugCollectWasmCoverage)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTypeAssertionFailed)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kBuildRefTypeBitfield)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCheckIsOnCentralStack)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kCountUnoptimizedWasmToJSWrapper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kDisallowWasmCodegen)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kEstimateCurrentMemoryConsumption)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFlushLiftoffCode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kFreezeWasmLazyCompilation)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGenerateWasmCompilationHints)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetWasmExceptionTagId)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetWasmExceptionValues)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kGetWasmRecoveredTrapCount)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kHasUnoptimizedWasmToJSWrapper)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsLiftoffFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsTurboFanFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsUncompiledWasmFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsWasmCode)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsWasmDebugFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsWasmPartialOOBWriteNoop)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kIsWasmTrapHandlerEnabled)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetWasmCompileControls)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kSetWasmInstantiateControls)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmArray)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmCompiledExportWrappersCount)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmDeoptsExecutedCount)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmDeoptsExecutedForFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmEnterDebugging)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmGenerateRandomModule)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmGetNumberOfInstances)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmLeaveDebugging)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmNumCodeSpaces)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmStruct)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmSwitchToTheCentralStackCount)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTierUpFunction)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTraceEnter)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTraceExit)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTraceMemory)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTriggerCodeGC)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTraceGlobal)),
            ExternalReference::address(&ExternalReference::Create(Runtime::kWasmTriggerTierUpForTesting)),
            ExternalReference::address(&ExternalReference::Create(
                Runtime::kJSFinalizationRegistryRegisterWeakCellWithUnregisterToken,
            )),
            ExternalReference::address(&ExternalReference::Create(Runtime::kJSWeakRefAddToKeptObjects)),
        ];
        for i in 0..Self::kNumExternalReferences {
            *(&raw mut (*this).tags_ordered_by_address_ as *mut u32).offset(i as isize) = i;
        }
        let addr_by_tag_less_than = ExternalReferenceList_ctor_Lambda { this_: this };
        sort_u32_ptr_Lambda(
            begin_u32_1000(&raw mut (*this).tags_ordered_by_address_),
            end_u32_1000(&raw mut (*this).tags_ordered_by_address_),
            addr_by_tag_less_than,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceList_ctor_Lambda {
    pub this_: *mut ExternalReferenceList,
}

impl ExternalReferenceList_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u32, b: u32) -> bool {
        *(&raw mut (*(*this).this_).external_reference_by_tag_ as *mut usize).offset(a as isize)
            < *(&raw mut (*(*this).this_).external_reference_by_tag_ as *mut usize).offset(b as isize)
    }
}

impl ExternalReferenceList {
    pub const kNumExternalReferencesList: u32 = 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1;

    pub const kNumExternalReferencesIntrinsics: u32 = 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1;

    pub const kNumExternalReferences: u32 = Self::kNumExternalReferencesList + Self::kNumExternalReferencesIntrinsics;
}

// Translate the signature IDs in the effect handler table from canonical to
// module-relative or vice-versa.
pub unsafe fn local_TranslateEffectHandlersTable_Lambda_Vector_const_u8_Lambda_336_80e61(
    ret: *mut UniqueArray_u8,
    effect_handlers: Vector_const_u8,
    translate_sig_id: NativeModuleDeserializer_TranslateEffectHandlersToCanonical_Lambda,
) {
    if effect_handlers.empty() {
        *ret = UniqueArray_u8::new();
        return;
    }
    let mut src: *const u8 = effect_handlers.begin();
    let end: *const u8 = effect_handlers.end();
    let mut result = vector_u8::new();
    let _result = rt::guard(&raw mut result);
    vector_u8::reserve(&raw mut result, effect_handlers.size());
    while src < end {
        let pc_offset = LEBHelper::read_u32v(&raw mut src);
        let tag_and_kind_val = LEBHelper::read_u32v(&raw mut src);
        let tag_index: EffectHandlerTagIndex = {
            let mut v_1 = rt::room!(EffectHandlerTagIndex);
            *v_1.tag_and_kind() = tag_and_kind_val;
            v_1
        };
        rt::local!(buf, [u8; 5]);
        let mut ptr = buf as *mut u8;
        LEBHelper::write_u32v(&raw mut ptr, pc_offset);
        vector_u8::insert_u8_ptr_0(
            &raw mut result,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut result)),
            buf as *mut u8,
            ptr,
        );
        ptr = buf as *mut u8;
        LEBHelper::write_u32v(&raw mut ptr, tag_and_kind_val);
        vector_u8::insert_u8_ptr_0(
            &raw mut result,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut result)),
            buf as *mut u8,
            ptr,
        );
        if !tag_index.is_switch() {
            let handler_pos = LEBHelper::read_u32v(&raw mut src);
            let old_sig_id = LEBHelper::read_u32v(&raw mut src);
            let new_sig_id = NativeModuleDeserializer_TranslateEffectHandlersToCanonical_Lambda::call(
                &raw const translate_sig_id,
                old_sig_id,
            );
            ptr = buf as *mut u8;
            LEBHelper::write_u32v(&raw mut ptr, handler_pos);
            vector_u8::insert_u8_ptr_0(
                &raw mut result,
                __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut result)),
                buf as *mut u8,
                ptr,
            );
            ptr = buf as *mut u8;
            LEBHelper::write_u32v(&raw mut ptr, new_sig_id);
            vector_u8::insert_u8_ptr_0(
                &raw mut result,
                __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut result)),
                buf as *mut u8,
                ptr,
            );
        }
    }
    UniqueArray_u8::CopiedFrom(ret, span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut result));
}

pub unsafe fn local_TranslateEffectHandlersTable_Lambda_Vector_const_u8_Lambda_336_a6341(
    ret: *mut UniqueArray_u8,
    effect_handlers: Vector_const_u8,
    translate_sig_id: NativeModuleSerializer_TranslateEffectHandlersToModuleRelative_Lambda,
) {
    if effect_handlers.empty() {
        *ret = UniqueArray_u8::new();
        return;
    }
    let mut src: *const u8 = effect_handlers.begin();
    let end: *const u8 = effect_handlers.end();
    let mut result = vector_u8::new();
    let _result = rt::guard(&raw mut result);
    vector_u8::reserve(&raw mut result, effect_handlers.size());
    while src < end {
        let pc_offset = LEBHelper::read_u32v(&raw mut src);
        let tag_and_kind_val = LEBHelper::read_u32v(&raw mut src);
        let tag_index: EffectHandlerTagIndex = {
            let mut v_1 = rt::room!(EffectHandlerTagIndex);
            *v_1.tag_and_kind() = tag_and_kind_val;
            v_1
        };
        rt::local!(buf, [u8; 5]);
        let mut ptr = buf as *mut u8;
        LEBHelper::write_u32v(&raw mut ptr, pc_offset);
        vector_u8::insert_u8_ptr_0(
            &raw mut result,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut result)),
            buf as *mut u8,
            ptr,
        );
        ptr = buf as *mut u8;
        LEBHelper::write_u32v(&raw mut ptr, tag_and_kind_val);
        vector_u8::insert_u8_ptr_0(
            &raw mut result,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut result)),
            buf as *mut u8,
            ptr,
        );
        if !tag_index.is_switch() {
            let handler_pos = LEBHelper::read_u32v(&raw mut src);
            let old_sig_id = LEBHelper::read_u32v(&raw mut src);
            let new_sig_id = NativeModuleSerializer_TranslateEffectHandlersToModuleRelative_Lambda::call(
                &raw const translate_sig_id,
                old_sig_id,
            );
            ptr = buf as *mut u8;
            LEBHelper::write_u32v(&raw mut ptr, handler_pos);
            vector_u8::insert_u8_ptr_0(
                &raw mut result,
                __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut result)),
                buf as *mut u8,
                ptr,
            );
            ptr = buf as *mut u8;
            LEBHelper::write_u32v(&raw mut ptr, new_sig_id);
            vector_u8::insert_u8_ptr_0(
                &raw mut result,
                __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut result)),
                buf as *mut u8,
                ptr,
            );
        }
    }
    UniqueArray_u8::CopiedFrom(ret, span_const_u8::__Cr_new_vector_u8_ref_vector_u8_ref_465_9386c(&raw mut result));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleSerializer {
    pub native_module_: *const NativeModule,
    pub code_table_: Vector_const_WasmCode_ptr,
    pub import_statuses_: Vector_const_WellKnownImport,
    // Map back canonical signature IDs to module-local IDs. Initialized lazily.
    pub canonical_sig_ids_to_module_local_ids_: unordered_map_u32_u32,
    // Effect handler tables with canonical signature indices translated to
    // module-relative indices.
    pub translated_effect_handlers_: unordered_map_dce0,
    pub write_called_: bool,
    pub total_written_code_: usize,
    pub num_turbofan_functions_: i32,
}

impl rt::Destroy for NativeModuleSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeModuleSerializer) { NativeModuleSerializer::dtor(this) }
}

impl NativeModuleSerializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_dce0::dtor(&raw mut (*this).translated_effect_handlers_);
        unordered_map_u32_u32::dtor(&raw mut (*this).canonical_sig_ids_to_module_local_ids_);
    }

    pub unsafe fn ctor(
        this: *mut Self,
        module: *const NativeModule,
        code_table: Vector_const_WasmCode_ptr,
        import_statuses: Vector_const_WellKnownImport,
    ) {
        (*this).native_module_ = module;
        (*this).code_table_ = code_table;
        (*this).import_statuses_ = import_statuses;
        (*this).canonical_sig_ids_to_module_local_ids_ = unordered_map_u32_u32::new();
        (*this).translated_effect_handlers_ = unordered_map_dce0::new();
        (*this).write_called_ = false;
        (*this).total_written_code_ = 0;
        (*this).num_turbofan_functions_ = 0;
    }

    pub unsafe fn MeasureCode(this: *mut Self, mut code: *const WasmCode) -> usize {
        if code.is_null() {
            return size_of::<u8>();
        }
        if WasmCode::tier(code) != execution_tier::kTurbofan {
            return size_of::<u8>();
        }
        // Coverage-instrumented code contains embedded raw pointers to coverage
        // counter arrays that are not relocatable. Skip serialization so the
        // function gets recompiled on deserialization with fresh coverage data.
        // Return sizeof(uint8_t) to match the single-byte marker (kEagerFunction)
        // written by WriteCode.
        if (*v8_flags.p()).wasm_code_coverage.to_bool() {
            return size_of::<u8>();
        }
        rt::local!(effect_handlers, UniqueArray_u8);
        Self::TranslateEffectHandlersToModuleRelative(effect_handlers, this, WasmCode::effect_handlers(code));
        let _effect_handlers = rt::guard(effect_handlers);
        let effect_handlers_size = UniqueArray_u8::size(effect_handlers);
        unordered_map_dce0::emplace_WasmCode_ptr_ref_UniqueArray_u8(
            &raw mut (*this).translated_effect_handlers_,
            &raw mut code,
            effect_handlers,
        );
        kCodeHeaderSize
            .wrapping_add(WasmCode::instructions(code).size())
            .wrapping_add(WasmCode::reloc_info(code).size())
            .wrapping_add(WasmCode::source_positions(code).size())
            .wrapping_add(WasmCode::inlining_positions(code).size())
            .wrapping_add(WasmCode::trapping_instructions_data(code).size())
            .wrapping_add(WasmCode::deopt_data(code).size())
            .wrapping_add(effect_handlers_size)
    }

    pub unsafe fn Measure(this: *mut Self) -> usize {
        let mut size: usize = MeasureHeader(NativeModule::compile_imports((*this).native_module_))
            .wrapping_add(size_of::<usize>())
            .wrapping_add(size_of::<usize>())
            .wrapping_add((*this).import_statuses_.size().wrapping_mul(size_of::<WellKnownImport>()));
        // From {WriteCode}, called repeatedly.
        for code in rt::values((*this).code_table_.begin(), (*this).code_table_.end()) {
            size = size.wrapping_add(Self::MeasureCode(this, code));
        }
        // Tiering budget, wrote in {Write} directly.
        size = size.wrapping_add(
            ((*NativeModule::module((*this).native_module_)).num_declared_functions as usize)
                .wrapping_mul(size_of::<u32>()),
        );
        size
    }

    pub unsafe fn WriteHeader(this: *mut Self, writer: *mut Writer, total_code_size: usize) {
        // Serialize the set of detected features; this contains
        // - all features detected during module decoding,
        // - all features detected during function body decoding, and
        // - some features detected during compilation; some might still be missing
        //   because installing code and publishing detected features is not atomic.
        Writer::Write_usize(
            writer,
            &CompilationState::detected_features(NativeModule::compilation_state((*this).native_module_))
                .base
                .ToIntegral(),
        );
        Writer::Write_usize(writer, &raw const total_code_size);
        Writer::WriteVector_const_WellKnownImport(
            writer,
            VectorOf_Vector_const_WellKnownImport_ref((*this).import_statuses_),
        );
    }

    pub unsafe fn WriteCode(
        this: *mut Self,
        code: *const WasmCode,
        writer: *mut Writer,
        function_index_map: *const flat_hash_map_WasmCodePointer_5673,
    ) {
        if code.is_null() {
            Writer::Write_u8(writer, kLazyFunction_.p());
            return;
        }
        // Only serialize TurboFan code, as Liftoff code can contain breakpoints or
        // non-relocatable constants.
        if WasmCode::tier(code) != execution_tier::kTurbofan {
            // We check if the function has been executed already. If so, we serialize
            // it as {kEagerFunction} so that upon deserialization the function will
            // get eagerly compiled with Liftoff (if enabled). If the function has not
            // been executed yet, we serialize it as {kLazyFunction}, and the function
            // will not get compiled upon deserialization.
            let native_module = WasmCode::native_module(code);
            let budget = __atomic_base_u32_0::load(
                &raw const (*NativeModule::tiering_budget_array(native_module)
                    .offset(
                        declared_function_index(NativeModule::module(native_module), WasmCode::index(code)) as isize
                    ))
                .base
                .base,
                memory_order_relaxed,
            );
            Writer::Write_u8(
                writer,
                if budget == (*v8_flags.p()).wasm_tiering_budget.to_i32() as u32 {
                    kLazyFunction_.p()
                } else {
                    kEagerFunction_.p()
                },
            );
            return;
        }
        // Coverage-instrumented code contains embedded raw pointers to coverage
        // counter arrays that are not relocatable. Treat it as an eager function
        // so it gets recompiled with fresh coverage data upon deserialization.
        if (*v8_flags.p()).wasm_code_coverage.to_bool() {
            Writer::Write_u8(writer, kEagerFunction_.p());
            return;
        }
        (*this).num_turbofan_functions_ = (*this).num_turbofan_functions_.wrapping_add(1);
        Writer::Write_u8(writer, kTurboFanFunction_.p());
        // Write the size of the entire code section, followed by the code header.
        Writer::Write_i32(writer, &WasmCode::constant_pool_offset(code));
        Writer::Write_i32(writer, &WasmCode::safepoint_table_offset(code));
        Writer::Write_i32(writer, &WasmCode::handler_table_offset(code));
        Writer::Write_i32(writer, &WasmCode::code_comments_offset(code));
        Writer::Write_i32(writer, &WasmCode::jump_table_info_offset(code));
        Writer::Write_i32(writer, &WasmCode::unpadded_binary_size(code));
        Writer::Write_i32(writer, &WasmCode::stack_slots(code));
        Writer::Write_i32(writer, &WasmCode::ool_spills(code));
        Writer::Write_u32(writer, &WasmCode::raw_tagged_parameter_slots_for_serialization(code));
        Writer::Write_u32(writer, &(WasmCode::instructions(code).size() as u32));
        Writer::Write_u32(writer, &(WasmCode::reloc_info(code).size() as u32));
        Writer::Write_u32(writer, &(WasmCode::source_positions(code).size() as u32));
        Writer::Write_u32(writer, &(WasmCode::inlining_positions(code).size() as u32));
        Writer::Write_u32(writer, &(WasmCode::deopt_data(code).size() as u32));
        Writer::Write_u32(writer, &(WasmCode::trapping_instructions_data(code).size() as u32));
        let it = unordered_map_dce0::find(&raw mut (*this).translated_effect_handlers_, &raw const code);
        let effect_handlers =
            Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(&raw const (*it.op_arrow()).second));
        Writer::Write_u32(writer, &(effect_handlers.size() as u32));
        Writer::Write_Kind(writer, &WasmCode::kind(code));
        Writer::Write_ExecutionTier(writer, &WasmCode::tier(code));
        // Get a pointer to the destination buffer, to hold relocated code.
        let serialized_code_start: *mut u8 = Writer::current_buffer(writer).begin();
        let code_start = serialized_code_start;
        let code_size: usize = WasmCode::instructions(code).size();
        Writer::Skip(writer, code_size);
        // Write the reloc info, source positions, inlining positions and protected
        // code.
        Writer::WriteVector_const_u8(writer, WasmCode::reloc_info(code));
        Writer::WriteVector_const_u8(writer, WasmCode::source_positions(code));
        Writer::WriteVector_const_u8(writer, WasmCode::inlining_positions(code));
        Writer::WriteVector_const_u8(writer, WasmCode::deopt_data(code));
        Writer::WriteVector_const_u8(writer, WasmCode::trapping_instructions_data(code));
        Writer::WriteVector_const_u8(writer, effect_handlers);
        rt::memcpy(code_start as *mut rt::c_void, WasmCode::instructions(code).begin() as *const rt::c_void, code_size);
        // Relocate the code.
        let kMask: i32 = 16320;
        rt::local!(orig_iter, RelocIterator);
        RelocIterator::ctor_Vector_u8(
            orig_iter,
            WasmCode::instructions(code),
            WasmCode::reloc_info(code),
            WasmCode::constant_pool(code),
            kMask,
        );
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitAllocation::ForNonExecutableMemory(
            &raw mut jit_allocation,
            code_start as usize,
            WasmCode::instructions(code).size(),
            thread_isolation_jit_allocation_type::kWasmCode,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        {
            rt::local!(iter, WritableRelocIterator);
            WritableRelocIterator::ctor_Vector_u8(
                iter,
                &raw mut jit_allocation,
                Vector_u8::new_u8_ptr(code_start, WasmCode::instructions(code).size()),
                WasmCode::reloc_info(code),
                (code_start as usize).wrapping_add(WasmCode::constant_pool_offset(code) as usize),
                kMask,
            );
            while !RelocIteratorBase_WritableRelocInfo::done(iter as *const RelocIteratorBase_WritableRelocInfo) {
                let mode =
                    RelocInfo::rmode(RelocIteratorBase_RelocInfo::rinfo(orig_iter as *mut RelocIteratorBase_RelocInfo));
                match mode {
                    RelocInfo::WASM_CALL => {
                        let orig_target = RelocInfo::wasm_call_address(RelocIteratorBase_RelocInfo::rinfo(
                            orig_iter as *mut RelocIteratorBase_RelocInfo,
                        ));
                        let tag = NativeModule::GetFunctionIndexFromJumpTableSlot((*this).native_module_, orig_target);
                        SetWasmCalleeTag(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            tag,
                        );
                    }
                    RelocInfo::WASM_STUB_CALL => {
                        let target = RelocInfo::wasm_stub_call_address(RelocIteratorBase_RelocInfo::rinfo(
                            orig_iter as *mut RelocIteratorBase_RelocInfo,
                        ));
                        let tag = NativeModule::GetBuiltinInJumptableSlot((*this).native_module_, target) as u32;
                        SetWasmCalleeTag(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            tag,
                        );
                    }
                    RelocInfo::WASM_CANONICAL_SIG_ID => {
                        let canonical_sig_id = RelocInfo::wasm_canonical_sig_id(RelocIteratorBase_RelocInfo::rinfo(
                            orig_iter as *mut RelocIteratorBase_RelocInfo,
                        ));
                        let module_local_sig_id = Self::CanonicalSigIdToModuleLocalTypeId(this, canonical_sig_id);
                        WritableRelocInfo::set_wasm_canonical_sig_id(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            module_local_sig_id,
                        );
                    }
                    RelocInfo::WASM_CODE_POINTER_TABLE_ENTRY => {
                        let target = RelocInfo::wasm_code_pointer_table_entry(RelocIteratorBase_RelocInfo::rinfo(
                            orig_iter as *mut RelocIteratorBase_RelocInfo,
                        ));
                        let function_index = *raw_hash_map_991b::at_WasmCodePointer_7cda(
                            function_index_map as *const raw_hash_map_991b,
                            &raw const target,
                        );
                        WritableRelocInfo::set_wasm_code_pointer_table_entry(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            WasmCodePointer::new_u32(function_index),
                            SKIP_ICACHE_FLUSH,
                        );
                    }
                    RelocInfo::WASM_CODE_POINTER => {
                        WritableRelocInfo::set_wasm_code_pointer(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            0,
                        );
                    }
                    RelocInfo::EXTERNAL_REFERENCE => {
                        let orig_target = RelocInfo::target_external_reference(RelocIteratorBase_RelocInfo::rinfo(
                            orig_iter as *mut RelocIteratorBase_RelocInfo,
                        ));
                        let ext_ref_tag =
                            ExternalReferenceList::tag_from_address(ExternalReferenceList::Get(), orig_target);
                        SetWasmCalleeTag(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            ext_ref_tag,
                        );
                    }
                    RelocInfo::INTERNAL_REFERENCE | RelocInfo::INTERNAL_REFERENCE_ENCODED => {
                        let orig_target = RelocInfo::target_internal_reference(RelocIteratorBase_RelocInfo::rinfo(
                            orig_iter as *mut RelocIteratorBase_RelocInfo,
                        ));
                        let offset: usize = orig_target.wrapping_sub(WasmCode::instruction_start(code));
                        Assembler::deserialization_set_target_internal_reference_at(
                            RelocInfo::pc(RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ) as *const RelocInfo),
                            offset,
                            &raw mut jit_allocation,
                            mode,
                        );
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                RelocIteratorBase_WritableRelocInfo::next(iter as *mut RelocIteratorBase_WritableRelocInfo);
                RelocIteratorBase_RelocInfo::next(orig_iter as *mut RelocIteratorBase_RelocInfo);
            }
        }
        // If we copied to an aligned buffer, copy code into serialized buffer.
        if code_start != serialized_code_start {
            rt::memcpy(serialized_code_start as *mut rt::c_void, code_start as *const rt::c_void, code_size);
        }
        (*this).total_written_code_ = (*this).total_written_code_.wrapping_add(code_size);
    }

    pub unsafe fn WriteTieringBudget(this: *mut Self, writer: *mut Writer) {
        let mut i: usize = 0;
        while i < (*NativeModule::module((*this).native_module_)).num_declared_functions as usize {
            Writer::Write_u32(
                writer,
                &__atomic_base_u32_0::load(
                    &raw const (*NativeModule::tiering_budget_array((*this).native_module_).add(i)).base.base,
                    memory_order_relaxed,
                ),
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn CanonicalSigIdToModuleLocalTypeId(this: *mut Self, canonical_sig_id: u32) -> u32 {
        if unordered_map_u32_u32::empty(&raw const (*this).canonical_sig_ids_to_module_local_ids_) {
            let module = NativeModule::module((*this).native_module_);
            let num_types = vector_TypeDefinition::size(&raw const (*module).types);
            let mut local_id: u32 = 0;
            while (local_id as usize) < num_types {
                'next: {
                    // Only add function signatures.
                    if !WasmModule::has_signature(module, ModuleTypeIndex { base: TypeIndex { index: local_id } }) {
                        break 'next;
                    }
                    let canonical_id =
                        WasmModule::canonical_sig_id(module, ModuleTypeIndex { base: TypeIndex { index: local_id } });
                    // Try to emplace, skip if an entry exists already. It does not matter
                    // which local type ID we use if multiple types got canonicalized to the
                    // same ID.
                    unordered_map_u32_u32::emplace_pair_u32_u32(
                        &raw mut (*this).canonical_sig_ids_to_module_local_ids_,
                        &mut make_pair_u32_ref_u32_ref(canonical_id.base.index, local_id),
                    );
                }
                local_id = local_id.wrapping_add(1);
            }
        }
        let it = unordered_map_u32_u32::find(
            &raw mut (*this).canonical_sig_ids_to_module_local_ids_,
            &raw const canonical_sig_id,
        );
        (*it.op_arrow()).second
    }

    pub unsafe fn TranslateEffectHandlersToModuleRelative(
        ret: *mut UniqueArray_u8,
        this: *mut Self,
        effect_handlers: Vector_const_u8,
    ) {
        local_TranslateEffectHandlersTable_Lambda_Vector_const_u8_Lambda_336_a6341(
            ret,
            effect_handlers,
            NativeModuleSerializer_TranslateEffectHandlersToModuleRelative_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleSerializer_TranslateEffectHandlersToModuleRelative_Lambda {
    pub this_: *mut NativeModuleSerializer,
}

impl NativeModuleSerializer_TranslateEffectHandlersToModuleRelative_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, sig: u32) -> u32 {
        NativeModuleSerializer::CanonicalSigIdToModuleLocalTypeId((*this).this_, sig)
    }
}

impl NativeModuleSerializer {
    pub unsafe fn Write(this: *mut Self, writer: *mut Writer) -> bool {
        (*this).write_called_ = true;
        let mut total_code_size: usize = 0;
        for code in rt::values((*this).code_table_.begin(), (*this).code_table_.end()) {
            if !code.is_null()
                && WasmCode::tier(code) == execution_tier::kTurbofan
                && !(*v8_flags.p()).wasm_code_coverage.to_bool()
            {
                total_code_size = total_code_size.wrapping_add(WasmCode::instructions(code).size());
            }
        }
        Self::WriteHeader(this, writer, total_code_size);
        rt::local!(function_index_map, flat_hash_map_WasmCodePointer_5673);
        NativeModule::CreateIndirectCallTargetToFunctionIndexMap(function_index_map, (*this).native_module_);
        let _function_index_map = rt::guard(function_index_map);
        for code in rt::values((*this).code_table_.begin(), (*this).code_table_.end()) {
            Self::WriteCode(this, code, writer, function_index_map);
        }
        // No TurboFan-compiled functions in jitless mode.
        if !FlagValues::wasm_jitless.to_bool() && !(*v8_flags.p()).wasm_code_coverage.to_bool() {
            // If not a single function was written, serialization was not successful.
            if (*this).num_turbofan_functions_ == 0 {
                return false;
            }
        }
        let _cmp = CmpEQImpl_usize_usize((*this).total_written_code_, total_code_size);
        rt::check!(_cmp, V8_Fatal, c"total_written_code_ == total_code_size");
        Self::WriteTieringBudget(this, writer);
        true
    }
}

impl WasmSerializer {
    pub unsafe fn ctor(this: *mut Self, native_module: *mut NativeModule) {
        (*this).native_module_ = native_module;
        WasmCodeRefScope::ctor(&raw mut (*this).code_ref_scope_);
        (*this).code_table_ = vector_WasmCode_ptr::new();
        (*this).import_statuses_ = vector_WellKnownImport::new();
        {
            rt::temp!(t_1, pair_3604);
            NativeModule::SnapshotCodeTable(t_1.p(), native_module);
            let a_2 = t_1.live();
            tuple_d4c2::op_assign_3e9f(
                &mut tie_eb29(&raw mut (*this).code_table_, &raw mut (*this).import_statuses_),
                a_2,
            )
        };
    }

    pub unsafe fn GetSerializedNativeModuleSize(this: *const Self) -> usize {
        rt::local!(serializer, NativeModuleSerializer);
        NativeModuleSerializer::ctor(
            serializer,
            (*this).native_module_,
            base_VectorOf_vector_WasmCode_ptr_ref_vector_WasmCode_ptr_ref_256_7d734(&raw const (*this).code_table_),
            base_VectorOf_vector_WellKnownImport_ref_vector_WellKnownImport_ref_256_04229(
                &raw const (*this).import_statuses_,
            ),
        );
        let _serializer = rt::guard(serializer);
        NativeModuleSerializer::Measure(serializer)
    }

    pub unsafe fn SerializeNativeModule(this: *const Self, buffer: Vector_u8) -> bool {
        rt::local!(serializer, NativeModuleSerializer);
        NativeModuleSerializer::ctor(
            serializer,
            (*this).native_module_,
            base_VectorOf_vector_WasmCode_ptr_ref_vector_WasmCode_ptr_ref_256_7d734(&raw const (*this).code_table_),
            base_VectorOf_vector_WellKnownImport_ref_vector_WellKnownImport_ref_256_04229(
                &raw const (*this).import_statuses_,
            ),
        );
        let _serializer = rt::guard(serializer);
        let measured_size = NativeModuleSerializer::Measure(serializer);
        if buffer.size() < measured_size {
            return false;
        }
        let mut writer = Writer::new(buffer);
        WriteHeader(
            &raw mut writer,
            NativeModule::enabled_features((*this).native_module_),
            NativeModule::compile_imports((*this).native_module_),
        );
        if !NativeModuleSerializer::Write(serializer, &raw mut writer) {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializationUnit {
    pub src_code_buffer: Vector_const_u8,
    pub code: unique_ptr_WasmCode,
    pub jump_tables: NativeModule_JumpTablesRef,
}

impl rt::Destroy for DeserializationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializationUnit) { DeserializationUnit::dtor(this) }
}

impl DeserializationUnit {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            src_code_buffer: Vector_const_u8::new(),
            code: unique_ptr_WasmCode::new_default_delete_WasmCode_0(),
            jump_tables: NativeModule_JumpTablesRef::new(),
        }
    }

    #[inline]
    pub unsafe fn new_DeserializationUnit_ref(p1: *mut Self) -> Self {
        Self {
            src_code_buffer: (*p1).src_code_buffer,
            code: unique_ptr_WasmCode::new(&raw mut (*p1).code),
            jump_tables: (*p1).jump_tables,
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).src_code_buffer = (*p1).src_code_buffer;
        unique_ptr_WasmCode::op_assign(&raw mut (*this).code, &raw mut (*p1).code);
        (*this).jump_tables = (*p1).jump_tables;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_WasmCode::dtor(&raw mut (*this).code); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializationQueue {
    pub mutex_: Mutex,
    pub queue_: queue_vector_DeserializationUnit,
}

impl rt::Destroy for DeserializationQueue {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializationQueue) { DeserializationQueue::dtor(this) }
}

impl DeserializationQueue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).queue_ = queue_vector_DeserializationUnit::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        queue_vector_DeserializationUnit::dtor(&raw mut (*this).queue_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, batch: *mut vector_DeserializationUnit) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        queue_vector_DeserializationUnit::emplace_vector_DeserializationUnit(&raw mut (*this).queue_, batch);
    }

    #[inline]
    pub unsafe fn Pop(ret: *mut vector_DeserializationUnit, this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if queue_vector_DeserializationUnit::empty(&raw const (*this).queue_) {
            *ret = vector_DeserializationUnit::new();
            return;
        }
        *ret = vector_DeserializationUnit::new_vector_DeserializationUnit_ref(queue_vector_DeserializationUnit::front(
            &raw mut (*this).queue_,
        ));
        let _batch = rt::guard(ret);
        queue_vector_DeserializationUnit::pop(&raw mut (*this).queue_);
        _batch.forget();
    }

    #[inline]
    pub unsafe fn PopAll(ret: *mut vector_DeserializationUnit, this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if queue_vector_DeserializationUnit::empty(&raw const (*this).queue_) {
            *ret = vector_DeserializationUnit::new();
            return;
        }
        *ret = vector_DeserializationUnit::new_vector_DeserializationUnit_ref(queue_vector_DeserializationUnit::front(
            &raw mut (*this).queue_,
        ));
        let _units = rt::guard(ret);
        queue_vector_DeserializationUnit::pop(&raw mut (*this).queue_);
        while !queue_vector_DeserializationUnit::empty(&raw const (*this).queue_) {
            vector_DeserializationUnit::insert_e029(
                ret,
                __wrap_iter_const_DeserializationUnit_ptr::new_DeserializationUnit_ptr_0(
                    vector_DeserializationUnit::end(ret),
                ),
                make_move_iterator_fca9(vector_DeserializationUnit::begin(queue_vector_DeserializationUnit::front(
                    &raw mut (*this).queue_,
                ))),
                make_move_iterator_fca9(vector_DeserializationUnit::end(queue_vector_DeserializationUnit::front(
                    &raw mut (*this).queue_,
                ))),
            );
            queue_vector_DeserializationUnit::pop(&raw mut (*this).queue_);
        }
        _units.forget();
    }

    #[inline]
    pub unsafe fn NumBatches(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        queue_vector_DeserializationUnit::size(&raw const (*this).queue_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleDeserializer {
    pub native_module_: *mut NativeModule,
    // Updated in {ReadCode}.
    pub remaining_code_size_: usize,
    pub current_code_space_: Vector_u8,
    pub current_jump_tables_: NativeModule_JumpTablesRef,
    pub lazy_functions_: vector_i32,
    pub eager_functions_: vector_i32,
}

impl rt::Destroy for NativeModuleDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeModuleDeserializer) { NativeModuleDeserializer::dtor(this) }
}

impl NativeModuleDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::dtor(&raw mut (*this).eager_functions_);
        vector_i32::dtor(&raw mut (*this).lazy_functions_);
    }

    #[inline]
    pub unsafe fn lazy_functions(this: *mut Self) -> Vector_const_i32 {
        VectorOf_vector_i32_ref(&raw mut (*this).lazy_functions_).to_Vector_const_i32_i32()
    }

    #[inline]
    pub unsafe fn eager_functions(this: *mut Self) -> Vector_const_i32 {
        VectorOf_vector_i32_ref(&raw mut (*this).eager_functions_).to_Vector_const_i32_i32()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeCodeTask {
    pub base: JobTask,
    pub deserializer_: *mut NativeModuleDeserializer,
    pub reloc_queue_: *mut DeserializationQueue,
    pub publish_queue_: DeserializationQueue,
    pub publishing_: atomic_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeCodeTask_vtable {
    pub destroy: unsafe fn(*mut DeserializeCodeTask),
    pub delete: unsafe fn(*mut DeserializeCodeTask),
    pub Run: unsafe fn(*mut DeserializeCodeTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const DeserializeCodeTask, usize) -> usize,
}

pub static DeserializeCodeTask_VTABLE: rt::Const<(rt::VTable<DeserializeCodeTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializeCodeTask_vtable {
            destroy: DeserializeCodeTask::dtor,
            delete: |p0| unsafe {
                DeserializeCodeTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: DeserializeCodeTask::Run,
            GetMaxConcurrency: DeserializeCodeTask::GetMaxConcurrency,
        },
    },));

impl DeserializeCodeTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DeserializeCodeTask_VTABLE.0.0.slots as *const rt::Table;
        DeserializationQueue::dtor(&raw mut (*this).publish_queue_);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        deserializer: *mut NativeModuleDeserializer,
        reloc_queue: *mut DeserializationQueue,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const DeserializeCodeTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).deserializer_ = deserializer;
        (*this).reloc_queue_ = reloc_queue;
        DeserializationQueue::ctor(&raw mut (*this).publish_queue_);
        (*this).publishing_ = atomic_bool::new_bool(false);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let mut finished: bool = false;
        while !finished {
            // Repeatedly publish everything that was copied already.
            finished = Self::TryPublishing(this, delegate);
            let mut batch = rt::room!(vector_DeserializationUnit);
            DeserializationQueue::Pop(&raw mut batch, (*this).reloc_queue_);
            let _batch = rt::guard(&raw mut batch);
            if vector_DeserializationUnit::empty(&raw const batch) {
                break;
            }
            for unit in rt::each(
                vector_DeserializationUnit::begin(&raw mut batch).__i_,
                vector_DeserializationUnit::end(&raw mut batch).__i_,
            ) {
                NativeModuleDeserializer::CopyAndRelocate((*this).deserializer_, unit);
            }
            DeserializationQueue::Add(
                &raw mut (*this).publish_queue_,
                &mut rt::scoped(vector_DeserializationUnit::new_vector_DeserializationUnit_ref(&raw mut batch)).0,
            );
            ((**(delegate as *const *const JobDelegate_vtable)).NotifyConcurrencyIncrease)(delegate);
        }
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, p1: usize) -> usize {
        // Number of copy&reloc batches, plus 1 if there is also something to
        // publish.
        let publish: bool = __atomic_base_bool_0::load(&raw const (*this).publishing_.base, memory_order_relaxed)
            == false
            && DeserializationQueue::NumBatches(&raw const (*this).publish_queue_) > 0;
        DeserializationQueue::NumBatches((*this).reloc_queue_).wrapping_add(if publish { 1i32 } else { 0i32 } as usize)
    }

    #[inline]
    pub unsafe fn TryPublishing(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        // Publishing is sequential, so only start publishing if no one else is.
        if __atomic_base_bool_0::exchange(&raw mut (*this).publishing_.base, true, memory_order_relaxed) {
            return false;
        }
        rt::local!(code_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_scope);
        let _code_scope = rt::guard(code_scope);
        loop {
            let mut yield_: bool = false;
            while !yield_ {
                let mut to_publish = rt::room!(vector_DeserializationUnit);
                DeserializationQueue::PopAll(&raw mut to_publish, &raw mut (*this).publish_queue_);
                let _to_publish = rt::guard(&raw mut to_publish);
                if vector_DeserializationUnit::empty(&raw const to_publish) {
                    break;
                }
                NativeModuleDeserializer::Publish(
                    (*this).deserializer_,
                    &mut rt::scoped(vector_DeserializationUnit::new_vector_DeserializationUnit_ref(
                        &raw mut to_publish,
                    ))
                    .0,
                );
                yield_ = ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate);
            }
            __atomic_base_bool_0::store(&raw mut (*this).publishing_.base, false, memory_order_relaxed);
            if yield_ {
                return true;
            }
            // After finishing publishing, check again if new work arrived in the mean
            // time. If so, continue publishing.
            if DeserializationQueue::NumBatches(&raw const (*this).publish_queue_) == 0 {
                break;
            }
            if __atomic_base_bool_0::exchange(&raw mut (*this).publishing_.base, true, memory_order_relaxed) {
                break;
            }
        }
        false
    }
}

impl NativeModuleDeserializer {
    pub unsafe fn ctor(this: *mut Self, native_module: *mut NativeModule) {
        (*this).native_module_ = native_module;
        (*this).remaining_code_size_ = 0;
        (*this).current_code_space_ = Vector_u8::new();
        (*this).current_jump_tables_ = NativeModule_JumpTablesRef::new();
        (*this).lazy_functions_ = vector_i32::new();
        (*this).eager_functions_ = vector_i32::new();
    }

    pub unsafe fn Read(this: *mut Self, reader: *mut Reader) {
        Self::ReadHeader(this, reader);
        let total_fns = NativeModule::num_functions((*this).native_module_);
        let first_wasm_fn = NativeModule::num_imported_functions((*this).native_module_);
        rt::local!(wasm_code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(wasm_code_ref_scope);
        let _wasm_code_ref_scope = rt::guard(wasm_code_ref_scope);
        rt::local!(reloc_queue, DeserializationQueue);
        DeserializationQueue::ctor(reloc_queue);
        let _reloc_queue = rt::guard(reloc_queue);
        // Create a new job without any workers; those are spawned on
        // {NotifyConcurrencyIncrease}.
        let mut job_handle = Platform::CreateJob(
            V8::GetCurrentPlatform(),
            task_priority::kUserVisible,
            __Cr_unique_ptr_JobTask_1a2db::new_0fd1(&mut rt::scoped(make_unique_febf(this, reloc_queue)).0),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_925b7.p() }),
        );
        let _job_handle = rt::guard(&raw mut job_handle);
        // Choose a batch size such that we do not create too small batches (>=100k
        // code bytes), but also not too many (<=100 batches).
        let kMinBatchSizeInBytes: usize = 100000;
        let batch_limit: usize = kMinBatchSizeInBytes.max((*this).remaining_code_size_ / 100);
        let mut batch = vector_DeserializationUnit::new();
        let _batch = rt::guard(&raw mut batch);
        let mut batch_size: usize = 0;
        for i in first_wasm_fn..total_fns {
            let mut unit = Self::ReadCode(this, i as i32, reader);
            let _unit = rt::guard(&raw mut unit);
            if !unit.code.to_bool() {
                continue;
            }
            batch_size = batch_size.wrapping_add(WasmCode::instructions(unit.code.op_arrow()).size());
            vector_DeserializationUnit::emplace_back_DeserializationUnit(&raw mut batch, &raw mut unit);
            if batch_size >= batch_limit {
                DeserializationQueue::Add(
                    reloc_queue,
                    &mut rt::scoped(vector_DeserializationUnit::new_vector_DeserializationUnit_ref(&raw mut batch)).0,
                );
                batch_size = 0;
                let this_1 = job_handle.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
            }
        }
        if !vector_DeserializationUnit::empty(&raw const batch) {
            DeserializationQueue::Add(
                reloc_queue,
                &mut rt::scoped(vector_DeserializationUnit::new_vector_DeserializationUnit_ref(&raw mut batch)).0,
            );
            let this_2 = job_handle.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_2);
        }
        // Wait for all tasks to finish, while participating in their work.
        let this_3 = job_handle.op_arrow();
        ((**(this_3 as *const *const JobHandle_vtable)).Join)(this_3);
        Self::ReadTieringBudget(this, reader);
        let _cmp = CmpEQImpl_i32_usize(0, Reader::current_size(reader));
        rt::check!(_cmp, V8_Fatal, c"0 == reader->current_size()");
    }

    pub unsafe fn ReadHeader(this: *mut Self, reader: *mut Reader) {
        let detected_features = WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(
            EnumSet_WasmDetectedFeature_usize::FromIntegral(Reader::Read_usize(reader)),
        );
        {
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new_WasmDetectedFeatures(&mut CompilationState::UpdateDetectedFeatures(
                    NativeModule::compilation_state((*this).native_module_),
                    detected_features,
                ))];
        }
        (*this).remaining_code_size_ = Reader::Read_usize(reader);
        let imported = (*NativeModule::module((*this).native_module_)).num_imported_functions;
        if imported > 0 {
            let well_known_imports = Reader::ReadVector_WellKnownImport(reader, imported as usize);
            WellKnownImportsList::Initialize_Vector_const_WellKnownImport(
                &raw mut (*(NativeModule::module((*this).native_module_) as *mut WasmModule))
                    .type_feedback
                    .well_known_imports,
                well_known_imports,
            );
        }
    }

    pub unsafe fn ReadCode(this: *mut Self, fn_index: i32, reader: *mut Reader) -> DeserializationUnit {
        let code_kind = Reader::Read_u8(reader);
        if code_kind == kLazyFunction {
            vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut (*this).lazy_functions_, &raw const fn_index);
            return DeserializationUnit {
                src_code_buffer: Vector_const_u8::new(),
                code: unique_ptr_WasmCode::new_default_delete_WasmCode_0(),
                jump_tables: NativeModule_JumpTablesRef {
                    jump_table_start: kNullAddress,
                    far_jump_table_start: kNullAddress,
                },
            };
        }
        if code_kind == kEagerFunction {
            vector_i32::__Cr_push_back_i32_ref_d2721(&raw mut (*this).eager_functions_, &raw const fn_index);
            return DeserializationUnit {
                src_code_buffer: Vector_const_u8::new(),
                code: unique_ptr_WasmCode::new_default_delete_WasmCode_0(),
                jump_tables: NativeModule_JumpTablesRef {
                    jump_table_start: kNullAddress,
                    far_jump_table_start: kNullAddress,
                },
            };
        }
        let constant_pool_offset = Reader::Read_i32(reader);
        let safepoint_table_offset = Reader::Read_i32(reader);
        let handler_table_offset = Reader::Read_i32(reader);
        let code_comment_offset = Reader::Read_i32(reader);
        let jump_table_info_offset = Reader::Read_i32(reader);
        let unpadded_binary_size = Reader::Read_i32(reader);
        let stack_slot_count = Reader::Read_i32(reader);
        let ool_spill_count = Reader::Read_i32(reader);
        let tagged_parameter_slots = Reader::Read_u32(reader);
        let code_size = Reader::Read_u32(reader);
        let reloc_size = Reader::Read_u32(reader);
        let source_position_size = Reader::Read_u32(reader);
        let inlining_position_size = Reader::Read_u32(reader);
        let deopt_data_size = Reader::Read_u32(reader);
        // TODO(mliedtke): trapping_instructions_data is the first part of the
        // meta_data_ array. Ideally the sizes would be in the same order...
        let trapping_instructions_size = Reader::Read_u32(reader);
        let effect_handlers_size = Reader::Read_u32(reader);
        let kind = Reader::Read_Kind(reader);
        let tier = Reader::Read_ExecutionTier(reader);
        if (*this).current_code_space_.size() < code_size as usize {
            // Allocate the next code space. Don't allocate more than 90% of
            // {kMaxCodeSpaceSize}, to leave some space for jump tables.
            // Perform the division first to avoid overflow.
            let max_reservation = RoundUp_64_u32(
                ((*v8_flags.p()).wasm_max_code_space_size_mb.to_u32().wrapping_mul(MB as u32) / 10).wrapping_mul(9),
            ) as usize;
            let code_space_size: usize = max_reservation.min((*this).remaining_code_size_);
            let mut t_2: pair_Vector_u8_JumpTablesRef =
                NativeModule::AllocateForDeserializedCode((*this).native_module_, code_space_size);
            tuple_Vector_u8_ref_JumpTablesRef_ref::op_assign_Vector_u8_JumpTablesRef_0(
                &mut tie_Vector_u8_JumpTablesRef(
                    &raw mut (*this).current_code_space_,
                    &raw mut (*this).current_jump_tables_,
                ),
                &raw mut t_2,
            );
            let _cmp = CmpLEImpl_u32_usize(code_size, (*this).current_code_space_.size());
            rt::check!(_cmp, V8_Fatal, c"code_size <= current_code_space_.size()");
            rt::check!((*this).current_jump_tables_.is_valid(), V8_Fatal, c"current_jump_tables_.is_valid()");
        }
        let mut unit = DeserializationUnit::new();
        let _unit = rt::guard(&raw mut unit);
        unit.src_code_buffer = Reader::ReadVector_u8(reader, code_size as usize);
        let reloc_info = Reader::ReadVector_u8(reader, reloc_size as usize);
        let source_pos = Reader::ReadVector_u8(reader, source_position_size as usize);
        let inlining_pos = Reader::ReadVector_u8(reader, inlining_position_size as usize);
        let deopt_data = Reader::ReadVector_u8(reader, deopt_data_size as usize);
        let trapping_instructions = Reader::ReadVector_u8(reader, trapping_instructions_size as usize);
        let raw_effect_handlers = Reader::ReadVector_u8(reader, effect_handlers_size as usize);
        rt::local!(effect_handlers, UniqueArray_u8);
        Self::TranslateEffectHandlersToCanonical(effect_handlers, this, raw_effect_handlers);
        let _effect_handlers = rt::guard(effect_handlers);
        let instructions: Vector_u8 = (*this).current_code_space_.SubVector(0, code_size as usize);
        Vector_u8::op_add_assign(&raw mut (*this).current_code_space_, code_size as usize);
        (*this).remaining_code_size_ = (*this).remaining_code_size_.wrapping_sub(code_size as usize);
        unique_ptr_WasmCode::op_assign(
            &raw mut unit.code,
            &mut rt::scoped(NativeModule::AddDeserializedCode(
                (*this).native_module_,
                fn_index,
                instructions,
                stack_slot_count,
                ool_spill_count,
                tagged_parameter_slots,
                safepoint_table_offset,
                handler_table_offset,
                constant_pool_offset,
                code_comment_offset,
                jump_table_info_offset,
                unpadded_binary_size,
                trapping_instructions,
                reloc_info,
                source_pos,
                inlining_pos,
                deopt_data,
                kind,
                tier,
                Vector_const_u8::new_u8_18446744073709551615(UniqueArray_u8::as_span(effect_handlers)),
            ))
            .0,
        );
        unit.jump_tables = (*this).current_jump_tables_;
        _unit.forget();
        unit
    }

    pub unsafe fn TranslateEffectHandlersToCanonical(
        ret: *mut UniqueArray_u8,
        this: *mut Self,
        effect_handlers: Vector_const_u8,
    ) {
        local_TranslateEffectHandlersTable_Lambda_Vector_const_u8_Lambda_336_80e61(
            ret,
            effect_handlers,
            NativeModuleDeserializer_TranslateEffectHandlersToCanonical_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleDeserializer_TranslateEffectHandlersToCanonical_Lambda {
    pub this_: *mut NativeModuleDeserializer,
}

impl NativeModuleDeserializer_TranslateEffectHandlersToCanonical_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, sig: u32) -> u32 {
        WasmModule::canonical_sig_id(
            NativeModule::module((*(*this).this_).native_module_),
            ModuleTypeIndex { base: TypeIndex { index: sig } },
        )
        .base
        .index
    }
}

impl NativeModuleDeserializer {
    pub unsafe fn CopyAndRelocate(this: *mut Self, unit: *const DeserializationUnit) {
        rt::local!(jit_allocation, WritableJitAllocation);
        ThreadIsolation::RegisterJitAllocation(
            jit_allocation,
            WasmCode::instructions((*unit).code.op_arrow()).begin() as usize,
            WasmCode::instructions((*unit).code.op_arrow()).size(),
            thread_isolation_jit_allocation_type::kWasmCode,
            false,
        );
        let _jit_allocation = rt::guard(jit_allocation);
        WritableJitAllocation::CopyCode(
            jit_allocation,
            0,
            (*unit).src_code_buffer.begin(),
            (*unit).src_code_buffer.size(),
        );
        // Relocate the code.
        let kMask: i32 = RelocInfo::ModeMask(RelocInfo::WASM_CALL)
            | RelocInfo::ModeMask(RelocInfo::WASM_STUB_CALL)
            | RelocInfo::ModeMask(RelocInfo::WASM_CANONICAL_SIG_ID)
            | RelocInfo::ModeMask(RelocInfo::WASM_CODE_POINTER_TABLE_ENTRY)
            | RelocInfo::ModeMask(RelocInfo::WASM_CODE_POINTER)
            | RelocInfo::ModeMask(RelocInfo::EXTERNAL_REFERENCE)
            | RelocInfo::ModeMask(RelocInfo::INTERNAL_REFERENCE)
            | RelocInfo::ModeMask(RelocInfo::INTERNAL_REFERENCE_ENCODED);
        {
            rt::local!(iter, WritableRelocIterator);
            WritableRelocIterator::ctor_Vector_u8(
                iter,
                jit_allocation,
                WasmCode::instructions((*unit).code.op_arrow()),
                WasmCode::reloc_info((*unit).code.op_arrow()),
                WasmCode::constant_pool((*unit).code.op_arrow()),
                kMask,
            );
            while !RelocIteratorBase_WritableRelocInfo::done(iter as *const RelocIteratorBase_WritableRelocInfo) {
                let mode = RelocInfo::rmode(RelocIteratorBase_WritableRelocInfo::rinfo(
                    iter as *mut RelocIteratorBase_WritableRelocInfo,
                ) as *const RelocInfo);
                match mode {
                    RelocInfo::WASM_CALL => {
                        let tag = GetWasmCalleeTag(RelocIteratorBase_WritableRelocInfo::rinfo(
                            iter as *mut RelocIteratorBase_WritableRelocInfo,
                        ) as *mut RelocInfo);
                        let target = NativeModule::GetNearCallTargetForFunction(
                            (*this).native_module_,
                            tag,
                            &raw const (*unit).jump_tables,
                        );
                        WritableRelocInfo::set_wasm_call_address(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            target,
                        );
                    }
                    RelocInfo::WASM_STUB_CALL => {
                        let tag = GetWasmCalleeTag(RelocIteratorBase_WritableRelocInfo::rinfo(
                            iter as *mut RelocIteratorBase_WritableRelocInfo,
                        ) as *mut RelocInfo);
                        let target = NativeModule::GetJumpTableEntryForBuiltin(
                            (*this).native_module_,
                            tag as Builtin,
                            &raw const (*unit).jump_tables,
                        );
                        WritableRelocInfo::set_wasm_stub_call_address(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            target,
                        );
                    }
                    RelocInfo::WASM_CANONICAL_SIG_ID => {
                        // This is intentional: in serialized code, we patched embedded
                        // canonical signature IDs with their module-specific equivalents,
                        // so although the accessor is called "wasm_canonical_sig_id()", what
                        // we get back is actually a module-specific signature ID, which we
                        // now need to translate back to a canonical ID.
                        let module_local_sig_id = ModuleTypeIndex {
                            base: TypeIndex {
                                index: RelocInfo::wasm_canonical_sig_id(RelocIteratorBase_WritableRelocInfo::rinfo(
                                    iter as *mut RelocIteratorBase_WritableRelocInfo,
                                )
                                    as *const RelocInfo),
                            },
                        };
                        let canonical_sig_id = WasmModule::canonical_sig_id(
                            NativeModule::module((*this).native_module_),
                            module_local_sig_id,
                        );
                        WritableRelocInfo::set_wasm_canonical_sig_id(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            canonical_sig_id.base.index,
                        );
                    }
                    RelocInfo::WASM_CODE_POINTER_TABLE_ENTRY => {
                        let function_index = RelocInfo::wasm_code_pointer_table_entry(
                            RelocIteratorBase_WritableRelocInfo::rinfo(iter as *mut RelocIteratorBase_WritableRelocInfo)
                                as *const RelocInfo,
                        )
                        .value() as usize;
                        let target = NativeModule::GetCodePointerHandle(
                            (*this).native_module_,
                            checked_cast_u32_CheckOnFailure_usize(function_index) as i32,
                        );
                        WritableRelocInfo::set_wasm_code_pointer_table_entry(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            target,
                            SKIP_ICACHE_FLUSH,
                        );
                    }
                    RelocInfo::WASM_CODE_POINTER => {
                        WritableRelocInfo::set_wasm_code_pointer(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            (*unit).code.get() as usize,
                        );
                    }
                    RelocInfo::EXTERNAL_REFERENCE => {
                        let tag = GetWasmCalleeTag(RelocIteratorBase_WritableRelocInfo::rinfo(
                            iter as *mut RelocIteratorBase_WritableRelocInfo,
                        ) as *mut RelocInfo);
                        let address = ExternalReferenceList::address_from_tag(ExternalReferenceList::Get(), tag);
                        WritableRelocInfo::set_target_external_reference(
                            RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ),
                            address,
                            SKIP_ICACHE_FLUSH,
                        );
                    }
                    RelocInfo::INTERNAL_REFERENCE | RelocInfo::INTERNAL_REFERENCE_ENCODED => {
                        let offset = RelocInfo::target_internal_reference(RelocIteratorBase_WritableRelocInfo::rinfo(
                            iter as *mut RelocIteratorBase_WritableRelocInfo,
                        ) as *mut RelocInfo);
                        let target: usize = WasmCode::instruction_start((*unit).code.op_arrow()).wrapping_add(offset);
                        Assembler::deserialization_set_target_internal_reference_at(
                            RelocInfo::pc(RelocIteratorBase_WritableRelocInfo::rinfo(
                                iter as *mut RelocIteratorBase_WritableRelocInfo,
                            ) as *const RelocInfo),
                            target,
                            jit_allocation,
                            mode,
                        );
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                RelocIteratorBase_WritableRelocInfo::next(iter as *mut RelocIteratorBase_WritableRelocInfo);
            }
        }
        // Finally, flush the icache for that code.
        FlushInstructionCache_void_ptr(
            WasmCode::instructions((*unit).code.op_arrow()).begin() as *mut rt::c_void,
            WasmCode::instructions((*unit).code.op_arrow()).size(),
        );
    }

    pub unsafe fn ReadTieringBudget(this: *mut Self, reader: *mut Reader) {
        let size_of_tiering_budget: usize = ((*NativeModule::module((*this).native_module_)).num_declared_functions
            as usize)
            .wrapping_mul(size_of::<u32>());
        if size_of_tiering_budget > Reader::current_size(reader) {
            return;
        }
        let serialized_budget = Reader::ReadVector_const_u8(reader, size_of_tiering_budget);
        rt::memcpy(
            NativeModule::tiering_budget_array((*this).native_module_) as *mut rt::c_void,
            serialized_budget.begin() as *const rt::c_void,
            size_of_tiering_budget,
        );
    }

    pub unsafe fn Publish(this: *mut Self, batch: *mut vector_DeserializationUnit) {
        let mut codes = vector_UnpublishedWasmCode::new();
        let _codes = rt::guard(&raw mut codes);
        vector_UnpublishedWasmCode::reserve(&raw mut codes, vector_DeserializationUnit::size(batch));
        for unit in rt::each(vector_DeserializationUnit::begin(batch).__i_, vector_DeserializationUnit::end(batch).__i_)
        {
            // We serialized the code assumptions for well-known imports (see
            // {WasmSerializer::import_statuses_}, so when publishing the deserialized
            // code here we do not need to pass any assumptions.
            vector_UnpublishedWasmCode::emplace_back_UnpublishedWasmCode(
                &raw mut codes,
                &mut rt::scoped(UnpublishedWasmCode {
                    code: unique_ptr_WasmCode::new(&raw mut (*unit).code),
                    assumptions: unique_ptr_AssumptionsJournal::new_fdd0(*UnpublishedWasmCode_kNoAssumptions.p()),
                    for_deopt: false,
                })
                .0,
            );
        }
        rt::local!(published_codes, vector_WasmCode_ptr);
        NativeModule::PublishCode_Vector_UnpublishedWasmCode(
            published_codes,
            (*this).native_module_,
            VectorOf_vector_UnpublishedWasmCode_ref(&raw mut codes),
        );
        let _published_codes = rt::guard(published_codes);
        for wasm_code in
            rt::values(vector_WasmCode_ptr::begin(published_codes).__i_, vector_WasmCode_ptr::end(published_codes).__i_)
        {
            WasmCode::MaybePrint(wasm_code);
            WasmCode::Validate(wasm_code);
        }
    }
}

pub unsafe fn HeaderMatches(
    data: Vector_const_u8,
    enabled_features: WasmEnabledFeatures,
    compile_imports: *const CompileTimeImports,
) -> bool {
    let header_size = MeasureHeader(compile_imports);
    if data.size() < header_size {
        return false;
    }
    rt::local!(current_header, SmallVector_u8_32);
    SmallVector_u8_32::ctor(current_header, header_size, rt::zeroed!(allocator_u8));
    let _current_header = rt::guard(current_header);
    let mut writer = Writer::new(VectorOf_SmallVector_u8_32_ref(current_header));
    WriteHeader(&raw mut writer, enabled_features, compile_imports);
    VectorOf_SmallVector_u8_32_ref(current_header).op_eq_u8(data.SubVector(0, header_size))
}

pub unsafe fn DeserializeNativeModule(
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    data: Vector_const_u8,
    wire_bytes_vec: *mut UniqueArray_const_u8,
    compile_imports: *const CompileTimeImports,
    source_url: string_view,
) -> MaybeDirectHandle_WasmModuleObject {
    if !IsWasmCodegenAllowed(isolate, DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate))) {
        return MaybeDirectHandle_WasmModuleObject::new();
    }
    if !HeaderMatches(data, enabled_features, compile_imports) {
        return MaybeDirectHandle_WasmModuleObject::new();
    }
    let mut detected_features = WasmDetectedFeatures::new();
    rt::local!(decode_result, Result__shared_ptr_WasmModule);
    DecodeWasmModule_Isolate_ptr(
        decode_result,
        isolate,
        enabled_features,
        Vector_const_u8::new_const_u8_18446744073709551615(UniqueArray_const_u8::as_span(wire_bytes_vec)),
        false,
        decoding_method::kDeserialize,
        &raw mut detected_features,
    );
    let _decode_result = rt::guard(decode_result);
    rt::check!(!Result__shared_ptr_WasmModule::failed(decode_result), V8_Fatal, c"!decode_result.failed()");
    let mut module = shared_ptr_WasmModule::__Cr_new_shared_ptr_WasmModule_ref_4aa13(
        Result__shared_ptr_WasmModule::value(decode_result),
    );
    let _module = rt::guard(&raw mut module);
    rt::check!(!op_eq_WasmModule(module, std::ptr::null_mut::<rt::c_void>()), V8_Fatal, c"(module) != nullptr");
    let wasm_engine = GetWasmEngine();
    let mut shared_native_module = WasmEngine::MaybeGetNativeModule(
        wasm_engine,
        Vector_const_u8::new_const_u8_18446744073709551615(UniqueArray_const_u8::as_span(wire_bytes_vec)),
        enabled_features,
        compile_imports,
    );
    let _shared_native_module = rt::guard(&raw mut shared_native_module);
    if shared_native_module.to_bool() {
        // For consistency, take ownership of the passed `wire_bytes_vec` also when
        // taking a module from cache.
        &mut rt::scoped(UniqueArray_const_u8::ReleaseData(wire_bytes_vec)).0 as *mut unique_ptr_const_u8_array;
        WasmEngine::UseNativeModuleInIsolate(wasm_engine, shared_native_module.get(), isolate);
    } else {
        let code_size_estimate = WasmCodeManager::EstimateNativeModuleCodeSize(module.get());
        {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_2, shared_ptr_NativeModule);
            *t_2.p() = WasmEngine::NewNativeModule(
                wasm_engine,
                isolate,
                enabled_features,
                detected_features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(t_1.p(), compile_imports);
                    t_1.live()
                },
                shared_ptr_const_WasmModule::new_WasmModule_0_418(&raw mut module),
                code_size_estimate,
            );
            shared_ptr_NativeModule::__Cr_op_assign_shared_ptr_NativeModule_ref_b74f8(
                &raw mut shared_native_module,
                t_2.live(),
            )
        };
        // We have to assign a compilation ID here, as it is required for a
        // potential re-compilation, e.g. triggered by
        // {EnterDebuggingForIsolate}. The value is -2 so that it is different
        // than the compilation ID of actual compilations, and also different than
        // the sentinel value of the CompilationState.
        CompilationState::set_compilation_id(NativeModule::compilation_state(shared_native_module.op_arrow()), -2);
        {
            rt::temp!(t_3, UniqueArray_const_u8);
            NativeModule::SetWireBytes(shared_native_module.op_arrow(), {
                UniqueArray_const_u8::ctor_const_u8(t_3.p(), wire_bytes_vec);
                t_3.live()
            });
        }
        rt::local!(deserializer, NativeModuleDeserializer);
        NativeModuleDeserializer::ctor(deserializer, shared_native_module.get());
        let _deserializer = rt::guard(deserializer);
        let mut reader = Reader::new(data.op_add(MeasureHeader(compile_imports)));
        NativeModuleDeserializer::Read(deserializer, &raw mut reader);
        CompilationState::InitializeAfterDeserialization(
            NativeModule::compilation_state(shared_native_module.op_arrow()),
            NativeModuleDeserializer::lazy_functions(deserializer),
            NativeModuleDeserializer::eager_functions(deserializer),
        );
        &mut rt::scoped(WasmEngine::UpdateNativeModuleCache(
            wasm_engine,
            false,
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54(shared_native_module),
            isolate,
        ))
        .0 as *mut shared_ptr_NativeModule;
        // Now publish the full set of detected features (read during
        // deserialization, so potentially more than from DecodeWasmModule above).
        detected_features =
            CompilationState::detected_features(NativeModule::compilation_state(shared_native_module.op_arrow()));
        PublishDetectedFeatures(detected_features, isolate, true);
    }
    let script = WasmEngine::GetOrCreateScript(wasm_engine, isolate, &raw const shared_native_module, source_url);
    let module_object = WasmModuleObject::New(isolate, script, MaybeDirectHandle_Map::new());
    // Finish the Wasm script now and make it public to the debugger.
    Debug::OnAfterCompile(Isolate::debug(isolate), script);
    // Log the code within the generated module for profiling.
    NativeModule::LogWasmCodes(shared_native_module.op_arrow(), isolate, script);
    MaybeDirectHandle_WasmModuleObject::new_WasmModuleObject(module_object)
}

// Support for serializing WebAssembly {NativeModule} objects. This class takes
// a snapshot of the module state at instantiation, and other code that modifies
// the module after that won't affect the serialized result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializer {
    pub native_module_: *mut NativeModule,
    // The {WasmCodeRefScope} keeps the pointers in {code_table_} alive.
    pub code_ref_scope_: WasmCodeRefScope,
    pub code_table_: vector_WasmCode_ptr,
    pub import_statuses_: vector_WellKnownImport,
}

impl rt::Destroy for WasmSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSerializer) { WasmSerializer::dtor(this) }
}

impl WasmSerializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_WellKnownImport::dtor(&raw mut (*this).import_statuses_);
        vector_WasmCode_ptr::dtor(&raw mut (*this).code_table_);
        WasmCodeRefScope::dtor(&raw mut (*this).code_ref_scope_);
    }

    // The data header consists of (see {WriteHeader}):
    // [0] magic number (uint32_t)
    // [1] version hash (uint32_t)
    // [2] supported CPU features (uint32_t)
    // [3] flag hash (uint32_t)
    // [4] enabled features (via flags and OT), with the trap handler state in the
    //     most significant bit (uint32_t)
    // [5] compile time imports (variable size)
    pub const kVersionHashOffset: usize = kUInt32Size as usize;
}
