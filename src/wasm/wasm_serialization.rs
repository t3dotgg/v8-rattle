// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-serialization.cc, src/wasm/wasm-serialization.h

use crate::include::v8_internal::{MB, NULL_ADDRESS};
use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::iterator::{__wrap_iter, begin, begin_const, end, end_const, make_move_iterator};
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, eq_x, shared_ptr, unique_ptr};
use crate::lib::ostream::{ostream, shl, shl_2};
use crate::lib::queue::QueueDeserializationUnit;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_237_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleWasmCode, tie};
use crate::lib::unordered_map::{UnorderedMapU32U32, UnorderedMapU8};
use crate::lib::utility::{PairWasmCodeVector, make_pair, pair};
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, check_eq_3, cmp_eq_impl_i32_usize, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::memory::{
    read_unaligned_value, read_unaligned_value_execution_tier, read_unaligned_value_wasm_code_kind,
    write_unaligned_value,
};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_2};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::codegen::reloc_info::{
    ICacheFlushMode, RelocInfo, RelocInfoMode, RelocIterator, RelocIteratorBase, WritableRelocInfo,
    WritableRelocIterator,
};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::common::globals::{UINT32_SIZE, WasmCodePointer};
use crate::src::copies::base::logging::cmp_le_impl_u32_usize;
use crate::src::copies::base::macros::round_up;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::copies::lib::algorithm::{lower_bound_u32, sort_with_comp_u32};
use crate::src::copies::lib::memory::make_unique_deserialize_code_task;
use crate::src::copies::lib::ostream::endl;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::map::Map;
use crate::src::runtime::runtime::FunctionId;
use crate::src::snapshot::snapshot_data::MAGIC_NUMBER_STATIC;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::version::Version;
use crate::src::wasm::compilation_environment::CompilationState;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::function_compiler::AssumptionsJournal;
use crate::src::wasm::leb_helper::{LEBHelper, MAX_VAR_INT32_SIZE};
use crate::src::wasm::module_compiler::publish_detected_features;
use crate::src::wasm::module_decoder::{DecodingMethod, decode_wasm_module_isolate};
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex};
use crate::src::wasm::wasm_code_manager::{
    JumpTablesRef, NO_ASSUMPTIONS, NativeModule, UnpublishedWasmCode, WasmCode, WasmCodeKind, WasmCodeManager,
    WasmCodeRefScope,
};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule, declared_function_index, is_wasm_codegen_allowed};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::Result;
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapU32WasmCodePointer};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorWasmCodePointer, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

/// Support for serializing WebAssembly {NativeModule} objects. This class takes
/// a snapshot of the module state at instantiation, and other code that modifies
/// the module after that won't affect the serialized result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializer {
    pub native_module: *mut NativeModule,
    /// The {WasmCodeRefScope} keeps the pointers in {code_table} alive.
    pub code_ref_scope: WasmCodeRefScope,
    pub code_table: vector<*mut WasmCode, allocator<*mut WasmCode>>,
    pub import_statuses: vector<WellKnownImport, allocator<WellKnownImport>>,
}

impl WasmSerializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<WellKnownImport, allocator<WellKnownImport>>::destroy(&raw mut (*this).import_statuses);
        vector::<*mut WasmCode, allocator<*mut WasmCode>>::destroy(&raw mut (*this).code_table);
        WasmCodeRefScope::destroy(&raw mut (*this).code_ref_scope);
    }

    /// The data header consists of (see {write_header}):
    /// [0] magic number (uint32_t)
    /// [1] version hash (uint32_t)
    /// [2] supported CPU features (uint32_t)
    /// [3] flag hash (uint32_t)
    /// [4] enabled features (via flags and OT), with the trap handler state in the
    ///     most significant bit (uint32_t)
    /// [5] compile time imports (variable size)
    pub const VERSION_HASH_OFFSET: usize = UINT32_SIZE as usize;
}

impl rt::Destroy for WasmSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmSerializer) { WasmSerializer::destroy(this) }
}

pub const LAZY_FUNCTION: u8 = 2;

pub static LAZY_FUNCTION_STATIC: rt::Const<u8> = rt::Const::new(LAZY_FUNCTION);

pub const EAGER_FUNCTION: u8 = 3;

pub static EAGER_FUNCTION_STATIC: rt::Const<u8> = rt::Const::new(EAGER_FUNCTION);

pub const TURBO_FAN_FUNCTION: u8 = 4;

pub static TURBO_FAN_FUNCTION_STATIC: rt::Const<u8> = rt::Const::new(TURBO_FAN_FUNCTION);

/// TODO(bbudge) Try to unify the various implementations of readers and writers
/// in Wasm, e.g. StreamProcessor and ZoneBuffer, with these.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Writer {
    pub start: *mut u8,
    pub end: *mut u8,
    pub pos: *mut u8,
}

impl Writer {
    #[inline]
    pub unsafe fn new(buffer: Vector<u8>) -> Self {
        Self { start: buffer.begin(), end: buffer.end(), pos: buffer.begin() }
    }

    #[inline]
    pub unsafe fn current_location(this: *const Self) -> *mut u8 { (*this).pos }

    #[inline]
    pub unsafe fn current_size(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).pos) as usize }

    #[inline]
    pub unsafe fn current_buffer(this: *const Self) -> Vector<u8> {
        Vector::<u8>::with_data(Self::current_location(this), Self::current_size(this))
    }

    #[inline]
    pub unsafe fn write_i32(this: *mut Self, value: *const i32) {
        write_unaligned_value::<i32>(Self::current_location(this) as usize, *value);
        (*this).pos = (*this).pos.add(size_of::<i32>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 8>(t.live(), rt::literal(b"wrote: \0")),
                                *value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<i32>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn write_u8(this: *mut Self, value: *const u8) {
        write_unaligned_value::<u8>(Self::current_location(this) as usize, *value);
        (*this).pos = (*this).pos.add(size_of::<u8>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 8>(t.live(), rt::literal(b"wrote: \0")),
                                *value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<u8>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn write_u32(this: *mut Self, value: *const u32) {
        write_unaligned_value::<u32>(Self::current_location(this) as usize, *value);
        (*this).pos = (*this).pos.add(size_of::<u32>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 8>(t.live(), rt::literal(b"wrote: \0")),
                                *value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<u32>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn write_usize(this: *mut Self, value: *const usize) {
        write_unaligned_value::<usize>(Self::current_location(this) as usize, *value);
        (*this).pos = (*this).pos.add(size_of::<usize>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 8>(t.live(), rt::literal(b"wrote: \0")),
                                *value,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<usize>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn write_execution_tier(this: *mut Self, value: *const ExecutionTier) {
        write_unaligned_value::<ExecutionTier>(Self::current_location(this) as usize, *value);
        (*this).pos = (*this).pos.add(size_of::<ExecutionTier>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 8>(t.live(), rt::literal(b"wrote: \0")),
                                *value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<ExecutionTier>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn write_wasm_code_kind(this: *mut Self, value: *const WasmCodeKind) {
        write_unaligned_value::<WasmCodeKind>(Self::current_location(this) as usize, *value);
        (*this).pos = (*this).pos.add(size_of::<WasmCodeKind>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 8>(t.live(), rt::literal(b"wrote: \0")),
                                *value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<WasmCodeKind>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn write_vector<T: Copy>(this: *mut Self, v: ConstVector<T>)
    where
        ConstVector<u8>: Cast<T>,
    {
        let bytes = <ConstVector<u8> as Cast<T>>::cast(v);
        if !bytes.empty() {
            rt::memcpy(
                Self::current_location(this) as *mut rt::c_void,
                bytes.begin() as *const rt::c_void,
                bytes.size(),
            );
            (*this).pos = (*this).pos.add(bytes.size());
        }
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl::<StdoutStream, 8>(
                        shl_2::<StdoutStream, usize>(
                            shl::<StdoutStream, 23>(
                                shl_2::<StdoutStream, usize>(
                                    shl::<StdoutStream, 17>(t.live(), rt::literal(b"wrote vector of \0")),
                                    v.size(),
                                ),
                                rt::literal(b" elements (total size \0"),
                            ),
                            bytes.size(),
                        ),
                        rt::literal(b" bytes)\0"),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn skip(this: *mut Self, size: usize) { (*this).pos = (*this).pos.add(size); }
}

pub trait Cast<S>: Sized {
    unsafe fn cast(input: ConstVector<S>) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reader {
    pub start: *const u8,
    pub end: *const u8,
    pub pos: *const u8,
}

impl Reader {
    #[inline]
    pub unsafe fn new(buffer: ConstVector<u8>) -> Self {
        Self { start: buffer.begin(), end: buffer.end(), pos: buffer.begin() }
    }

    #[inline]
    pub unsafe fn current_location(this: *const Self) -> *const u8 { (*this).pos }

    #[inline]
    pub unsafe fn current_size(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).pos) as usize }

    #[inline]
    pub unsafe fn read_i32(this: *mut Self) -> i32 {
        let value = read_unaligned_value::<i32>(Self::current_location(this) as usize);
        (*this).pos = (*this).pos.add(size_of::<i32>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 7>(t.live(), rt::literal(b"read: \0")),
                                value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<i32>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn read_u8(this: *mut Self) -> u8 {
        let value = read_unaligned_value::<u8>(Self::current_location(this) as usize);
        (*this).pos = (*this).pos.add(size_of::<u8>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 7>(t.live(), rt::literal(b"read: \0")),
                                value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<u8>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn read_u32(this: *mut Self) -> u32 {
        let value = read_unaligned_value::<u32>(Self::current_location(this) as usize);
        (*this).pos = (*this).pos.add(size_of::<u32>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 7>(t.live(), rt::literal(b"read: \0")),
                                value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<u32>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn read_usize(this: *mut Self) -> usize {
        let value = read_unaligned_value::<usize>(Self::current_location(this) as usize);
        (*this).pos = (*this).pos.add(size_of::<usize>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 7>(t.live(), rt::literal(b"read: \0")),
                                value,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<usize>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn read_execution_tier(this: *mut Self) -> ExecutionTier {
        let value = read_unaligned_value_execution_tier(Self::current_location(this) as usize);
        (*this).pos = (*this).pos.add(size_of::<ExecutionTier>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 7>(t.live(), rt::literal(b"read: \0")),
                                value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<ExecutionTier>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn read_wasm_code_kind(this: *mut Self) -> WasmCodeKind {
        let value = read_unaligned_value_wasm_code_kind(Self::current_location(this) as usize);
        (*this).pos = (*this).pos.add(size_of::<WasmCodeKind>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl_2::<StdoutStream, usize>(
                        shl::<StdoutStream, 9>(
                            shl_2::<StdoutStream, usize>(
                                shl::<StdoutStream, 7>(t.live(), rt::literal(b"read: \0")),
                                value as usize,
                            ),
                            rt::literal(b" sized: \0"),
                        ),
                        size_of::<WasmCodeKind>(),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn read_vector<T: Copy>(this: *mut Self, size: usize) -> ConstVector<T>
    where
        ConstVector<T>: Cast<u8>,
    {
        let bytes = ConstVector::<u8>::with_data((*this).pos, size * size_of::<T>());
        (*this).pos = (*this).pos.add(size * size_of::<T>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                ostream::shl(
                    shl::<StdoutStream, 2>(
                        shl_2::<StdoutStream, usize>(
                            shl::<StdoutStream, 14>(
                                shl_2::<StdoutStream, usize>(
                                    shl::<StdoutStream, 19>(
                                        shl_2::<StdoutStream, usize>(
                                            shl::<StdoutStream, 16>(t.live(), rt::literal(b"read vector of \0")),
                                            size,
                                        ),
                                        rt::literal(b" elements of size \0"),
                                    ),
                                    size_of::<T>(),
                                ),
                                rt::literal(b" (total size \0"),
                            ),
                            size * size_of::<T>(),
                        ),
                        rt::literal(b")\0"),
                    ) as *mut ostream,
                    Some(endl),
                );
            }
        }
        <ConstVector<T> as Cast<u8>>::cast(bytes)
    }
}

pub unsafe fn measure_header(compile_imports: *const CompileTimeImports) -> usize {
    // magic number, version hash, cpu features, flags
    // hash, enabled features (incl. trap handler)
    // length of constants_module.
    ((5 * UINT32_SIZE) as usize + size_of::<i32>() + size_of::<u32>())
        .wrapping_add(string::size(CompileTimeImports::constants_module(compile_imports)))
}

pub unsafe fn write_header(
    writer: *mut Writer,
    enabled_features: WasmEnabledFeatures,
    compile_imports: *const CompileTimeImports,
) {
    Writer::write_u32(writer, MAGIC_NUMBER_STATIC.p());
    Writer::write_u32(writer, &Version::hash());
    Writer::write_u32(writer, &CpuFeatures::supported_features().to_integral());
    Writer::write_u32(writer, &FlagList::hash());
    // Code compiled for the trap handler relies on it for bounds and null checks,
    // and embedders enable the trap handler independently of the flags, so its
    // state is stored in the most significant bit of the enabled features.
    let trap_handler_bit: u32 = 1 << 31;
    let mut features = enabled_features.base.to_integral() as u32;
    if is_trap_handler_enabled() {
        features |= trap_handler_bit;
    }
    Writer::write_u32(writer, &raw const features);
    Writer::write_i32(writer, &CompileTimeImports::flags(compile_imports).to_integral());
    let constants_module = CompileTimeImports::constants_module(compile_imports);
    Writer::write_u32(writer, &(string::size(constants_module) as u32));
    Writer::write_vector::<i8>(
        writer,
        vector_of_2::<*const string, ConstVector<i8>, *const i8, string>(constants_module),
    );
}

/// On Intel, call sites are encoded as a displacement. For linking and for
/// serialization/deserialization, we want to store/retrieve a tag (the function
/// index). On Intel, that means accessing the raw displacement.
/// On ARM64, call sites are encoded as either a literal load or a direct branch.
/// Other platforms simply require accessing the target address.
pub unsafe fn set_wasm_callee_tag(rinfo: *mut WritableRelocInfo, tag: u32) {
    write_unaligned_value::<u32>(RelocInfo::target_address_address(rinfo as *mut RelocInfo), tag);
}

pub unsafe fn get_wasm_callee_tag(rinfo: *mut RelocInfo) -> u32 {
    read_unaligned_value::<u32>(RelocInfo::target_address_address(rinfo))
}

/// tier
pub const CODE_HEADER_SIZE: usize = size_of::<u8>()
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
    + size_of::<WasmCodeKind>()
    + size_of::<ExecutionTier>();

/// A List of all isolate-independent external references. This is used to create
/// a tag from the Address of an external reference and vice versa.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceList {
    pub external_reference_by_tag: [usize; ExternalReferenceList::NUM_EXTERNAL_REFERENCES as usize],
    pub tags_ordered_by_address: [u32; ExternalReferenceList::NUM_EXTERNAL_REFERENCES as usize],
}

impl ExternalReferenceList {
    #[inline]
    pub unsafe fn tag_from_address(this: *const Self, ext_ref_address: usize) -> u32 {
        let tag_addr_less_than = move |tag: u32, searched_addr: usize| {
            *(&raw const (*this).external_reference_by_tag as *const usize).offset(tag as isize) < searched_addr
        };
        let it = lower_bound_u32(
            begin_const::<u32, 1000>(&raw const (*this).tags_ordered_by_address),
            end_const::<u32, 1000>(&raw const (*this).tags_ordered_by_address),
            &raw const ext_ref_address,
            tag_addr_less_than,
        );
        let tag = *it;
        tag
    }

    #[inline]
    pub unsafe fn address_from_tag(this: *const Self, tag: u32) -> usize {
        *(&raw const (*this).external_reference_by_tag as *const usize).offset(tag as isize)
    }

    #[inline]
    pub unsafe fn get() -> *const Self {
        if GET_LIST_GUARD.begin() {
            Self::construct(GET_LIST.p());
            GET_LIST_GUARD.end();
        } // Lazily initialized.
        GET_LIST.p()
    }
}

/// Lazily initialized.
pub static GET_LIST: rt::Global<ExternalReferenceList> = rt::Global::zeroed();

pub static GET_LIST_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ExternalReferenceList {
    /// Private constructor. There will only be a single instance of this object.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).external_reference_by_tag = [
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
            ExternalReference::address(&ExternalReference::wasm_web_assembly_compile()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_exception_get_arg()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_exception_is()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_exception_get_stack()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_global_get_value()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_global_set_value()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_global_value_of()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_instance_get_exports()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_instantiate()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_memory_map_descriptor()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_memory_get_buffer()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_memory_grow()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_memory_map_descriptor_map()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_memory_map_descriptor_unmap()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_memory_to_fixed_length_buffer()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_memory_to_resizable_buffer()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_module_custom_sections()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_module_exports()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_module_imports()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_table_get()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_table_get_length()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_table_grow()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_table_set()),
            ExternalReference::address(&ExternalReference::wasm_web_assembly_validate()),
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
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugBreakOnBytecode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadLookupSlotForCall)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArrayIncludes_Slow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArrayIndexOf)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArrayIsArray)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArraySpeciesConstructor)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GrowArrayElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsArray)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewArray)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NormalizeElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TransitionElementsKind)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::TransitionElementsKindWithKind,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsLoad64)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsStore64)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsAdd)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsAnd)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsCompareExchange)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsExchange)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsNumWaitersForTesting)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::AtomicsNumUnresolvedAsyncPromisesForTesting,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsOr)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsSub)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AtomicsXor)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetAllowAtomicsWait)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BigIntCompareToNumber)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BigIntCompareToString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BigIntEqualToBigInt)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BigIntEqualToNumber)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BigIntEqualToString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BigIntExponentiate)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BigIntToNumber)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BigIntUnaryOp)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ToBigInt)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ToBigIntConvertNumber)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ThrowConstructorNonCallableError,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowNotSuperConstructor)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowStaticPrototypeError)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ThrowSuperAlreadyCalledError,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowSuperNotCalled)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowUnsupportedSuperError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DefineClass)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadFromSuper)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadKeyedFromSuper)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreKeyedToSuper)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreToSuper)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::MapGrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::MapShrink)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::OrderedHashSetGrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetGrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetShrink)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::OrderedHashSetShrink)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TheHole)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WeakCollectionDelete)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WeakCollectionSet)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::OrderedHashMapGrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CompileOptimizedOSR)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::CompileOptimizedOSRFromMaglev,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::CompileOptimizedOSRFromMaglevInlined,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LogOrTraceOptimizedOSREntry)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CompileLazy)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::InstallBaselineCode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::InstallSFICode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NotifyDeoptimized)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObserveNode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ResolvePossiblyDirectEval)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::VerifyType)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CheckTurboshaftTypeOf)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PatchCompareOpBaselineCode)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::PatchCompareOpBaselineCodeAndThrow,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PatchBinopBaselineCode)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::PatchBinopBaselineCodeAndThrow,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PatchUnaryOpBaselineCode)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::PatchUnaryOpBaselineCodeAndThrow,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FunctionLogNextExecution)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::OptimizeMaglevEager)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StartMaglevOptimizeJob)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::OptimizeTurbofanEager)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StartTurbofanOptimizeJob)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::MarkLazyDeoptimizedOrFlushed,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DateCurrentTime)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ClearStepping)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CollectGarbage)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugAsyncFunctionSuspended)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugBreakAtEntry)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugCollectCoverage)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugGetLoadedScriptIds)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugOnFunctionCall)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DebugPrepareStepInSuspendedGenerator,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugPromiseThen)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugToggleBlockCoverage)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugTogglePreciseCoverage)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FunctionGetInferredName)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetBreakLocations)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetGeneratorScopeCount)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetGeneratorScopeDetails)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HandleDebuggerStatement)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsBreakOnException)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IterableForEach)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ProfileCreateSnapshotDataBlob,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ScheduleBreak)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ScriptLocationFromLine2)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::SetGeneratorScopeVariableValue,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IncBlockCounter)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ForInEnumerate)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ForInHasProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::Call)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FunctionGetScriptSource)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FunctionGetScriptId)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::FunctionGetScriptSourcePosition,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FunctionGetSourceCode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FunctionIsAPIFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AsyncFunctionAwait)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AsyncFunctionEnter)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AsyncFunctionReject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AsyncFunctionResolve)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AsyncGeneratorAwait)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AsyncGeneratorReject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AsyncGeneratorResolve)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::AsyncGeneratorYieldWithAwait,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreateJSGeneratorObject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GeneratorClose)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GeneratorGetFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GeneratorGetResumeMode)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ElementsTransitionAndStoreIC_Miss,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::KeyedLoadIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::KeyedStoreIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DefineKeyedOwnIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreInArrayLiteralIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DefineNamedOwnIC_Slow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::KeyedStoreIC_Slow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DefineKeyedOwnIC_Slow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadElementWithInterceptor)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadGlobalIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadGlobalIC_Slow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadIC_Miss_FromBaseline)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::PatchLoadICUninitializedBaseline,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::GetStringLengthAndUpdateFeedback,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadNoFeedbackIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadWithReceiverIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::LoadWithReceiverNoFeedbackIC_Miss,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadPropertyPastInterceptor)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreCallbackProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreGlobalIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StoreGlobalICNoFeedback_Miss,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreGlobalIC_Slow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DefineNamedOwnIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreInArrayLiteralIC_Slow)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StorePropertyPastInterceptor,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CloneObjectIC_Slow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CloneObjectIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::KeyedHasIC_Miss)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasElementWithInterceptor)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectAssignTryFastcase)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::Throw)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowTargetNonFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowCalledNonCallable)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ThrowConstructedNonConstructable,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ThrowConstructorReturnedNonObject,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowInvalidStringLength)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ThrowInvalidTypedArrayAlignment,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowIteratorError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowSpreadArgError)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ThrowIteratorResultNotAnObject,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowNoAccess)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowNotConstructor)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ThrowPatternAssignmentNonCoercible,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowRangeError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowReferenceError)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ThrowAccessedUninitializedVariable,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::VarargStackOverflow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowStackOverflow)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ThrowSymbolAsyncIteratorInvalid,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowSymbolIteratorInvalid)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowThrowMethodMissing)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowTypeError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowTypeErrorIfStrict)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ReThrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ReThrowWithMessage)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AccessCheck)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AllocateByteArray)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AllocateInYoungGeneration)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AllocateInOldGeneration)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AllocateInSharedHeap)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AllowDynamicFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreateAsyncFromSyncIterator)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreateListFromArrayLike)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DoubleToStringWithRadix)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::FatalProcessOutOfMemoryInAllocateRaw,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::FatalProcessOutOfMemoryInvalidArrayLength,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FatalInvalidSize)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetAndResetRuntimeCallStats)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::GetAndResetTurboProfilingData,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetTemplateObject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IncrementUseCounter)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::InvalidateStringWrapperToPrimitiveProtector,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::BytecodeBudgetInterrupt_Ignition,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::BytecodeBudgetInterruptWithStackCheck_Ignition,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::BytecodeBudgetInterrupt_Sparkplug,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::BytecodeBudgetInterruptWithStackCheck_Sparkplug,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::BytecodeBudgetInterrupt_Maglev,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::BytecodeBudgetLoopInterrupt_Maglev,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::NotifyContextCellStateWillChange,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewReferenceError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewTypeError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::OrdinaryHasInstance)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PropagateException)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ReportMessageFromMicrotask)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RunMicrotaskCallback)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PerformMicrotaskCheckpoint)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StackGuard)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::HandleNoHeapWritesInterrupts,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StackGuardWithGap)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TerminateExecution)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::Typeof)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::UnwindAndFindExceptionHandler,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::AddLhsIsStringConstantInternalize,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::AddRhsIsStringConstantInternalize,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FormatList)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FormatListToParts)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringToLowerCaseIntl)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringToLocaleLowerCase)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringToUpperCaseIntl)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreateArrayLiteral)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreateObjectLiteral)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetPrototypeProperties)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreateRegExpLiteral)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DynamicImportCall)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetImportMetaObject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetModuleNamespace)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetModuleNamespaceExport)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArrayBufferMaxByteLength)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsSmi)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::MaxSmi)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NumberToStringSlow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::Float64ToStringSlow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringParseFloat)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringParseInt)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringToNumber)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AddAsyncDisposableValue)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AddDictionaryProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AddDisposableValue)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AddPrivateBrand)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AllocateHeapNumber)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::CompleteInobjectSlackTrackingForMap,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CopyDataProperties)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::CopyDataPropertiesWithExcludedPropertiesOnStack,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreateDataProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreateIterResultObject)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::IterableToListWithInterceptor,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::CheckFastIterableToListPrototype,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreatePrivateAccessors)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DefineAccessorPropertyUnchecked,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DefineKeyedOwnPropertyInLiteral,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DefineGetterPropertyUnchecked,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DefineSetterPropertyUnchecked,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DeleteProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DisposeDisposableStack)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GeneratorYieldResult)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetDerivedMap)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetFunctionName)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::GetOwnPropertyDescriptorObject,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetOwnPropertyKeys)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetPrivateMember)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::HandleExceptionsInDisposeDisposableStack,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFastPackedElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasInPrototypeChain)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasPrivateMember)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::InitializeDisposableStack)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::InternalSetPrototype)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsJSReceiver)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::JSReceiverPreventExtensionsDontThrow,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::JSReceiverPreventExtensionsThrow,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::JSReceiverGetPrototypeOf)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::JSReceiverSetPrototypeOfDontThrow,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::JSReceiverSetPrototypeOfThrow,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadPrivateGetter)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadPrivateSetter)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewObject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectCreate)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectEntries)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectEntriesSkipFastPath)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectGetOwnPropertyNames)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ObjectGetOwnPropertyNamesTryFast,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectHasOwnProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasOwnConstDataProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectIsExtensible)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectKeys)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectValues)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ObjectValuesSkipFastPath)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::OptimizeObjectForAddingMultipleProperties,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetDataProperties)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetFunctionName)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetKeyedProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DefineObjectOwnProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetNamedProperty)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::SetOwnPropertyIgnoreAttributes,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ShrinkNameDictionary)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ShrinkSwissNameDictionary)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ToFastProperties)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ToLength)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ToName)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ToNumber)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ToNumeric)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ToObject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ToString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TryMigrateInstance)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::TryMigrateInstanceAndMarkMapAsMigrationTarget,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetPrivateMember)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableAdd)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableAllocate)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableDelete)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableDetailsAt)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableElementsCount)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableEquals)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableFindEntry)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableUpdate)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableValueAt)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SwissTableKeyAt)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::Add)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::Equal)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GreaterThan)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GreaterThanOrEqual)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LessThan)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LessThanOrEqual)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NotEqual)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StrictEqual)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StrictNotEqual)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ReferenceEqual)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::EnqueueMicrotask)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PromiseHookAfter)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PromiseHookBefore)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PromiseHookInit)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PromiseRejectEventFromStack)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PromiseRevokeReject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RejectPromise)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ResolvePromise)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ConstructSuppressedError)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ConstructAggregateErrorHelper,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ConstructInternalAggregateErrorHelper,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CheckProxyGetSetTrapResult)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CheckProxyHasTrapResult)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CheckProxyDeleteTrapResult)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetPropertyWithReceiver)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsJSProxy)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::JSProxyGetHandler)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::JSProxyGetTarget)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetPropertyWithReceiver)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpBuildIndices)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpGrowRegExpMatchInfo)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpExecMultiple)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpInitializeAndCompile)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpMatchGlobalAtom)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpReplaceRT)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpSplit)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpStringFromFlags)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StringReplaceNonGlobalRegExpWithFunction,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringSplit)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpExec)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::RegExpExperimentalOneshotExec,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowConstAssignError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowUsingAssignError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowAwaitUsingAssignError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DeclareEvalFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DeclareEvalVar)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DeclareGlobals)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DeclareModuleExports)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DeleteLookupSlot)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadLookupSlot)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LoadLookupSlotInsideTypeof)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::LoadLookupSlotForCall_Baseline,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewClosure)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewFunctionContext)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewRestParameter)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewSloppyArguments)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewStrictArguments)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PushBlockContext)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PushCatchContext)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PushWithContext)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StoreGlobalNoHoleCheckForReplLetOrConst,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreLookupSlot_Sloppy)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StoreLookupSlot_SloppyHoisting,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StoreLookupSlot_Strict)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ShadowRealmWrappedFunctionCreate,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ShadowRealmImportValue)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ShadowRealmThrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FlattenString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetSubstitution)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::InternalizeString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringAdd)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StringAdd_LhsIsStringConstant_Internalize,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StringAdd_RhsIsStringConstant_Internalize,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringBuilderConcat)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringCharCodeAt)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringCodePointAt)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringCompare)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringEqual)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringEscapeQuotes)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringGreaterThan)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringGreaterThanOrEqual)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringIsWellFormed)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringLastIndexOf)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringLessThan)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringLessThanOrEqual)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringMaxLength)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StringReplaceOneCharWithString,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringSubstring)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringToArray)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringToWellFormed)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreatePrivateNameSymbol)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreatePrivateBrandSymbol)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CreatePrivateSymbol)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SymbolDescriptiveString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SymbolIsPrivate)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::Abort)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AbortCSADcheck)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AbortJS)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ActiveTierIsIgnition)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ActiveTierIsSparkplug)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ActiveTierIsMaglev)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ActiveTierIsTurbofan)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AllocateHeapNumberWithValue)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArrayBufferDetachForceWasm)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArrayIteratorProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArraySpeciesProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AssertNotPeeled)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AssertPeeled)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BaselineOsr)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BenchMaglev)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BenchTurbofan)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BigIntMaxBits)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BlockAt)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::VerifyGetJSBuiltinState)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ClearFunctionFeedback)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ClearMegamorphicStubCache)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CompileBaseline)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::CompleteInobjectSlackTracking,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ConstructConsString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ConstructDouble)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ConstructInternalizedString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ConstructSlicedString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ConstructThinString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ConsumeCodeCache)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CurrentFrameIsTurbofan)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugPrint)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DebugPrintCppHeapPointerTable,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DebugPrintCppHeapPointerTableFilterTag,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DebugPrintExternalPointerTable,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DebugPrintExternalPointerTableFilterTag,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugPrintGeneric)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugPrintFloat)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugPrintPtr)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugPrintWord)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugTrace)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugTraceMinimal)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DeoptimizeFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DisableEagerInlining)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::DisableOptimizationFinalization,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DisallowCodegenFromStrings)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DisassembleFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::EnableCodeLoggingForTesting)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::EnsureFeedbackVectorForFunction,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FinalizeOptimization)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ForceFlush)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::MajorGCForCompilerTesting)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetAbstractModuleSource)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetBytecode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ExhaustInterruptBudget)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetCallable)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetCodeCache)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetFeedback)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetFunctionForCurrentFrame)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetInitializerFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetOptimizationStatus)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetUndetectable)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetWeakCollectionSize)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GlobalPrint)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasCowElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasDictionaryElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasDoubleElements)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::HasElementsInALargeObjectSpace,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFastElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFastProperties)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedBigInt64Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedBigUint64Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedFloat16Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedFloat32Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedFloat64Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedInt16Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedInt32Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedInt8Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedUint16Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedUint32Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::HasFixedUint8ClampedElements,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasFixedUint8Elements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasHoleyElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasObjectElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasPackedElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasSloppyArgumentsElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasSmiElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HasSmiOrObjectElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HaveSameMap)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::HeapObjectVerify)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ICsAreEnabled)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::InLargeObjectSpace)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::InstallBytecode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::InYoungGeneration)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::Is64Bit)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsAtomicsWaitAllowed)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsBeingInterpreted)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsConcatSpreadableProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::IsConcurrentRecompilationSupported,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::IsDictPropertyConstTrackingEnabled,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsEfficiencyModeEnabled)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::IsInPlaceInternalizableString,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsInternalizedString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringToCString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringUtf8Value)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsUndefinedDoubleEnabled)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsMaglevEnabled)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsSameHeapObject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsSharedString)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsInWritableSharedSpace)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsSparkplugEnabled)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsTurbofanEnabled)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsWasmTieringPredictable)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::MapIteratorProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NeverOptimizeFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NewRegExpWithBacktrackLimit)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NoElementsProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::NotifyContextDisposed)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetPriorityBestEffort)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetPriorityUserVisible)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetPriorityUserBlocking)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::OptimizeMaglevOnNextCall)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::OptimizeFunctionOnNextCall)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::OptimizeOsr)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::PrepareFunctionForOptimization,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PrintWithNameForAssert)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::PromiseSpeciesProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegExpSpeciesProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegexpHasBytecode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegexpHasNativeCode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegexpIsUnmodified)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegexpQuickCheckRejects)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RegexpTypeTag)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::Resume)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RunningInSimulator)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::RuntimeEvaluateREPL)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ScheduleGCInStackCheck)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SerializeDeserializeNow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetAllocationTimeout)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetDispatchTableGCInterval)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetBatterySaverMode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetForceSlowPath)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetIteratorProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SharedGC)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ShareObject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SimulateNewspaceFull)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringIsFlat)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StringIsOneByteRepresentation,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::StringIteratorProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::StringWrapperToPrimitiveProtector,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SystemBreak)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TakeHeapSnapshot)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TraceEnter)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TraceExit)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TurbofanStaticAssert)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::AssertEscapeAnalysisElided)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TypedArraySpeciesProtector)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WaitForBackgroundOptimization,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WaitUntilBlocked)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DeoptimizeNow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::LeakHole)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetHoleNaNLower)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetHoleNaNUpper)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetHoleNaN)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetUndefinedNaN)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArrayBufferDetach)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ArrayBufferSetDetachKey)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::GrowableSharedArrayBufferByteLength,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TypedArrayCopyElements)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TypedArrayGetBuffer)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TypedArraySet)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TypedArraySortFast)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowWasmJSPISuspendError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowWasmFXSuspendError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowWasmError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::ThrowWasmStackOverflow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmI32AtomicWait)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmI64AtomicWait)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmManagedObjectWait32)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmManagedObjectWait64)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmManagedObjectWaitRef)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmWaitqueueNew)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmMemoryGrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStackGuard)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStackGuardLoop)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmThrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmReThrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmThrowJSTypeError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmThrowTypeError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmThrowRangeError)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmThrowDataViewTypeError)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WasmThrowDataViewDetachedError,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmRefFunc)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WasmInternalFunctionCreateExternal,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmFunctionTableGet)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmFunctionTableSet)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTableInit)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTableCopy)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTableGrow)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTableFill)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmJSToWasmObject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmWasmToJSObject)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmExternConvertAny)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmCompileLazy)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmAllocateFeedbackVector)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmLiftoffDeoptFinish)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TierUpJSToWasmWrapper)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsWasmExternalFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::TierUpWasmToJSWrapper)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTriggerTierUp)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmDebugBreak)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WasmAllocateDescriptorStruct,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmArrayCopy)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmArrayNewSegment)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmArrayInitSegment)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmAllocateSuspender)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmSuspended)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmAllocateContinuation)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::ClearWasmSuspenderResumeField,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WasmCastToSpecialPrimitiveArray,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WasmStringAdd_NoMapCheck_Shared,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringNewSegmentWtf8)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringNewWtf8)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringNewWtf8Array)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringNewWtf16)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringNewWtf16Array)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringConst)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringMeasureUtf8)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringMeasureWtf8)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringEncodeWtf8)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringEncodeWtf16)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringEncodeWtf8Array)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringToUtf8Array)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringAsWtf8)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringViewWtf8Encode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringViewWtf8Slice)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringFromCodePoint)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStringHash)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmSubstring)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmSubstringShared)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmConfigureAllPrototypes)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WasmConfigureAllPrototypesOpt,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DebugCollectWasmCoverage)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTypeAssertionFailed)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::BuildRefTypeBitfield)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::CheckIsOnCentralStack)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::CountUnoptimizedWasmToJSWrapper,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::DisallowWasmCodegen)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::EstimateCurrentMemoryConsumption,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FlushLiftoffCode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::FreezeWasmLazyCompilation)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::GenerateWasmCompilationHints,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetWasmExceptionTagId)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetWasmExceptionValues)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::GetWasmRecoveredTrapCount)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::HasUnoptimizedWasmToJSWrapper,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsLiftoffFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsTurboFanFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsUncompiledWasmFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsWasmCode)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsWasmDebugFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsWasmPartialOOBWriteNoop)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::IsWasmTrapHandlerEnabled)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetWasmCompileControls)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::SetWasmInstantiateControls)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmArray)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WasmCompiledExportWrappersCount,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmDeoptsExecutedCount)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WasmDeoptsExecutedForFunction,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmEnterDebugging)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmGenerateRandomModule)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmGetNumberOfInstances)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmLeaveDebugging)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmNumCodeSpaces)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmStruct)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::WasmSwitchToTheCentralStackCount,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTierUpFunction)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTraceEnter)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTraceExit)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTraceMemory)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTriggerCodeGC)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTraceGlobal)),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::WasmTriggerTierUpForTesting)),
            ExternalReference::address(&ExternalReference::create_function_id(
                FunctionId::JSFinalizationRegistryRegisterWeakCellWithUnregisterToken,
            )),
            ExternalReference::address(&ExternalReference::create_function_id(FunctionId::JSWeakRefAddToKeptObjects)),
        ];
        for i in 0..Self::NUM_EXTERNAL_REFERENCES {
            *(&raw mut (*this).tags_ordered_by_address as *mut u32).offset(i as isize) = i;
        }
        let addr_by_tag_less_than = move |a: u32, b: u32| {
            *(&raw mut (*this).external_reference_by_tag as *mut usize).offset(a as isize)
                < *(&raw mut (*this).external_reference_by_tag as *mut usize).offset(b as isize)
        };
        sort_with_comp_u32(
            begin::<u32, 1000>(&raw mut (*this).tags_ordered_by_address),
            end::<u32, 1000>(&raw mut (*this).tags_ordered_by_address),
            addr_by_tag_less_than,
        );
    }

    pub const NUM_EXTERNAL_REFERENCES_LIST: u32 = 298;

    pub const NUM_EXTERNAL_REFERENCES_INTRINSICS: u32 = 702;

    pub const NUM_EXTERNAL_REFERENCES: u32 =
        Self::NUM_EXTERNAL_REFERENCES_LIST + Self::NUM_EXTERNAL_REFERENCES_INTRINSICS;
}

/// Translate the signature IDs in the effect handler table from canonical to
/// module-relative or vice-versa.
pub unsafe fn translate_effect_handlers_table(
    ret: *mut UniqueArray<u8>,
    effect_handlers: ConstVector<u8>,
    translate_sig_id: impl Fn(u32) -> u32 + Copy,
) {
    if effect_handlers.empty() {
        *ret = <UniqueArray<u8>>::new();
        return;
    }
    let mut src = effect_handlers.begin();
    let end = effect_handlers.end();
    rt::scoped!(vector<u8, allocator<u8>>, result = vector::<u8, allocator<u8>>::new());
    vector::<u8, allocator<u8>>::reserve_4(&raw mut result, effect_handlers.size());
    while src < end {
        let pc_offset = LEBHelper::read_u32v(&raw mut src);
        let tag_and_kind_val = LEBHelper::read_u32v(&raw mut src);
        let tag_index: EffectHandlerTagIndex = {
            let mut v = rt::room!(EffectHandlerTagIndex);
            *v.tag_and_kind() = tag_and_kind_val;
            v
        };
        rt::local!(buf, [u8; MAX_VAR_INT32_SIZE]);
        let mut ptr = buf as *mut u8;
        LEBHelper::write_u32v(&raw mut ptr, pc_offset);
        vector::<u8, allocator<u8>>::insert_copy_with_last_u8_ptr(
            &raw mut result,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut result)),
            buf as *mut u8,
            ptr,
        );
        ptr = buf as *mut u8;
        LEBHelper::write_u32v(&raw mut ptr, tag_and_kind_val);
        vector::<u8, allocator<u8>>::insert_copy_with_last_u8_ptr(
            &raw mut result,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut result)),
            buf as *mut u8,
            ptr,
        );
        if !tag_index.is_switch() {
            let handler_pos = LEBHelper::read_u32v(&raw mut src);
            let old_sig_id = LEBHelper::read_u32v(&raw mut src);
            let new_sig_id: u32 = translate_sig_id(old_sig_id);
            ptr = buf as *mut u8;
            LEBHelper::write_u32v(&raw mut ptr, handler_pos);
            vector::<u8, allocator<u8>>::insert_copy_with_last_u8_ptr(
                &raw mut result,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut result)),
                buf as *mut u8,
                ptr,
            );
            ptr = buf as *mut u8;
            LEBHelper::write_u32v(&raw mut ptr, new_sig_id);
            vector::<u8, allocator<u8>>::insert_copy_with_last_u8_ptr(
                &raw mut result,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut result)),
                buf as *mut u8,
                ptr,
            );
        }
    }
    <UniqueArray<u8>>::copied_from(ret, span::<u8, *const u8>::from_r_vector(&raw mut result));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleSerializer {
    pub native_module: *const NativeModule,
    pub code_table: ConstVector<*mut WasmCode>,
    pub import_statuses: ConstVector<WellKnownImport>,
    /// Map back canonical signature IDs to module-local IDs. Initialized lazily.
    pub canonical_sig_ids_to_module_local_ids: UnorderedMapU32U32,
    /// Effect handler tables with canonical signature indices translated to
    /// module-relative indices.
    pub translated_effect_handlers: UnorderedMapU8,
    pub write_called: bool,
    pub total_written_code: usize,
    pub num_turbofan_functions: i32,
}

impl NativeModuleSerializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapU8::destroy_2(&raw mut (*this).translated_effect_handlers);
        UnorderedMapU32U32::destroy(&raw mut (*this).canonical_sig_ids_to_module_local_ids);
    }
}

impl rt::Destroy for NativeModuleSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeModuleSerializer) { NativeModuleSerializer::destroy(this) }
}

impl NativeModuleSerializer {
    pub unsafe fn construct(
        this: *mut Self,
        module: *const NativeModule,
        code_table: ConstVector<*mut WasmCode>,
        import_statuses: ConstVector<WellKnownImport>,
    ) {
        (*this).native_module = module;
        (*this).code_table = code_table;
        (*this).import_statuses = import_statuses;
        (*this).canonical_sig_ids_to_module_local_ids = UnorderedMapU32U32::new();
        (*this).translated_effect_handlers = UnorderedMapU8::new();
        (*this).write_called = false;
        (*this).total_written_code = 0;
        (*this).num_turbofan_functions = 0;
        // TODO(mtrofin): persist the export wrappers. Ideally, we'd only persist
        // the unique ones, i.e. the cache.
    }

    pub unsafe fn measure_code(this: *mut Self, mut code: *const WasmCode) -> usize {
        if code.is_null() {
            return size_of::<u8>();
        }
        if !matches!(WasmCode::tier(code), ExecutionTier::Turbofan) {
            return size_of::<u8>();
        }
        // Coverage-instrumented code contains embedded raw pointers to coverage
        // counter arrays that are not relocatable. Skip serialization so the
        // function gets recompiled on deserialization with fresh coverage data.
        // Return sizeof(uint8_t) to match the single-byte marker (EAGER_FUNCTION)
        // written by write_code.
        if V8_FLAGS.wasm_code_coverage.to_bool() {
            return size_of::<u8>();
        }
        rt::object!(
            UniqueArray<u8>,
            effect_handlers = Self::translate_effect_handlers_to_module_relative(this, WasmCode::effect_handlers(code))
        );
        let effect_handlers_size = <UniqueArray<u8>>::size(effect_handlers);
        UnorderedMapU8::emplace::<
            *mut *const WasmCode,
            *mut UniqueArray<u8>,
            *mut *const WasmCode,
            UniqueArray<u8>,
            *mut *const WasmCode,
            *mut UniqueArray<u8>,
        >(&raw mut (*this).translated_effect_handlers, &raw mut code, effect_handlers);
        CODE_HEADER_SIZE
            .wrapping_add(WasmCode::instructions(code).size())
            .wrapping_add(WasmCode::reloc_info(code).size())
            .wrapping_add(WasmCode::source_positions(code).size())
            .wrapping_add(WasmCode::inlining_positions(code).size())
            .wrapping_add(WasmCode::trapping_instructions_data(code).size())
            .wrapping_add(WasmCode::deopt_data(code).size())
            .wrapping_add(effect_handlers_size)
    }

    pub unsafe fn measure(this: *mut Self) -> usize {
        // From {write_header}:
        // From {NativeModuleSerializer::write_header}:
        // total code size
        let mut size = measure_header(NativeModule::compile_imports((*this).native_module))
            .wrapping_add(size_of::<usize>())
            .wrapping_add(size_of::<usize>())
            .wrapping_add((*this).import_statuses.size() * size_of::<WellKnownImport>());
        // From {write_code}, called repeatedly.
        for code in rt::values((*this).code_table.begin(), (*this).code_table.end()) {
            size = size.wrapping_add(Self::measure_code(this, code));
        }
        // Tiering budget, wrote in {Write} directly.
        size = size.wrapping_add(
            (*NativeModule::module((*this).native_module)).num_declared_functions as usize * size_of::<u32>(),
        );
        size
    }

    pub unsafe fn write_header(this: *mut Self, writer: *mut Writer, total_code_size: usize) {
        // Serialize the set of detected features; this contains
        // - all features detected during module decoding,
        // - all features detected during function body decoding, and
        // - some features detected during compilation; some might still be missing
        //   because installing code and publishing detected features is not atomic.
        Writer::write_usize(
            writer,
            &CompilationState::detected_features(NativeModule::compilation_state((*this).native_module))
                .base
                .to_integral(),
        );
        Writer::write_usize(writer, &raw const total_code_size);
        Writer::write_vector::<WellKnownImport>(
            writer,
            vector_of_2::<
                ConstVector<WellKnownImport>,
                ConstVector<WellKnownImport>,
                *const WellKnownImport,
                ConstVector<WellKnownImport>,
            >((*this).import_statuses),
        );
    }

    pub unsafe fn write_code(
        this: *mut Self,
        code: *const WasmCode,
        writer: *mut Writer,
        function_index_map: *const FlatHashMapU32WasmCodePointer,
    ) {
        if code.is_null() {
            Writer::write_u8(writer, LAZY_FUNCTION_STATIC.p());
            return;
        }
        // Only serialize TurboFan code, as Liftoff code can contain breakpoints or
        // non-relocatable constants.
        if !matches!(WasmCode::tier(code), ExecutionTier::Turbofan) {
            // We check if the function has been executed already. If so, we serialize
            // it as {EAGER_FUNCTION} so that upon deserialization the function will
            // get eagerly compiled with Liftoff (if enabled). If the function has not
            // been executed yet, we serialize it as {LAZY_FUNCTION}, and the function
            // will not get compiled upon deserialization.
            let native_module = WasmCode::native_module(code);
            let budget = __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
                &raw const (*NativeModule::tiering_budget_array(native_module)
                    .offset(
                        declared_function_index(NativeModule::module(native_module), WasmCode::index(code)) as isize
                    ))
                .base
                .base,
                MEMORY_ORDER_RELAXED,
            );
            Writer::write_u8(
                writer,
                if budget == V8_FLAGS.wasm_tiering_budget.to_i32() as u32 {
                    LAZY_FUNCTION_STATIC.p()
                } else {
                    EAGER_FUNCTION_STATIC.p()
                },
            );
            return;
        }
        // Coverage-instrumented code contains embedded raw pointers to coverage
        // counter arrays that are not relocatable. Treat it as an eager function
        // so it gets recompiled with fresh coverage data upon deserialization.
        if V8_FLAGS.wasm_code_coverage.to_bool() {
            Writer::write_u8(writer, EAGER_FUNCTION_STATIC.p());
            return;
        }
        (*this).num_turbofan_functions = (*this).num_turbofan_functions.wrapping_add(1);
        Writer::write_u8(writer, TURBO_FAN_FUNCTION_STATIC.p());
        // Write the size of the entire code section, followed by the code header.
        Writer::write_i32(writer, &WasmCode::constant_pool_offset(code));
        Writer::write_i32(writer, &WasmCode::safepoint_table_offset(code));
        Writer::write_i32(writer, &WasmCode::handler_table_offset(code));
        Writer::write_i32(writer, &WasmCode::code_comments_offset(code));
        Writer::write_i32(writer, &WasmCode::jump_table_info_offset(code));
        Writer::write_i32(writer, &WasmCode::unpadded_binary_size(code));
        Writer::write_i32(writer, &WasmCode::stack_slots(code));
        Writer::write_i32(writer, &WasmCode::ool_spills(code));
        Writer::write_u32(writer, &WasmCode::raw_tagged_parameter_slots_for_serialization(code));
        Writer::write_u32(writer, &(WasmCode::instructions(code).size() as u32));
        Writer::write_u32(writer, &(WasmCode::reloc_info(code).size() as u32));
        Writer::write_u32(writer, &(WasmCode::source_positions(code).size() as u32));
        Writer::write_u32(writer, &(WasmCode::inlining_positions(code).size() as u32));
        Writer::write_u32(writer, &(WasmCode::deopt_data(code).size() as u32));
        Writer::write_u32(writer, &(WasmCode::trapping_instructions_data(code).size() as u32));
        let it = UnorderedMapU8::find_mut_ptr(&raw mut (*this).translated_effect_handlers, &raw const code);
        // We always call Measure() before serializing the module, so the map should
        // already be filled.
        let effect_handlers =
            ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(&raw const (*it.arrow()).second));
        Writer::write_u32(writer, &(effect_handlers.size() as u32));
        Writer::write_wasm_code_kind(writer, &WasmCode::kind(code));
        Writer::write_execution_tier(writer, &WasmCode::tier(code));
        // Get a pointer to the destination buffer, to hold relocated code.
        let serialized_code_start = Writer::current_buffer(writer).begin();
        let code_start = serialized_code_start;
        let code_size = WasmCode::instructions(code).size();
        Writer::skip(writer, code_size);
        // Write the reloc info, source positions, inlining positions and protected
        // code.
        Writer::write_vector::<u8>(writer, WasmCode::reloc_info(code));
        Writer::write_vector::<u8>(writer, WasmCode::source_positions(code));
        Writer::write_vector::<u8>(writer, WasmCode::inlining_positions(code));
        Writer::write_vector::<u8>(writer, WasmCode::deopt_data(code));
        Writer::write_vector::<u8>(writer, WasmCode::trapping_instructions_data(code));
        Writer::write_vector::<u8>(writer, effect_handlers);
        rt::memcpy(code_start as *mut rt::c_void, WasmCode::instructions(code).begin() as *const rt::c_void, code_size);
        // Relocate the code.
        let mask: i32 = 16320;
        rt::local!(
            orig_iter = RelocIterator::construct_with_instructions(
                WasmCode::instructions(code),
                WasmCode::reloc_info(code),
                WasmCode::constant_pool(code),
                mask
            )
        );
        let mut jit_allocation = rt::room!(WritableJitAllocation);
        WritableJitAllocation::for_non_executable_memory(
            &raw mut jit_allocation,
            code_start as usize,
            WasmCode::instructions(code).size(),
            JitAllocationType::WasmCode,
        );
        let _jit_allocation = rt::guard(&raw mut jit_allocation);
        {
            rt::local!(
                iter = WritableRelocIterator::construct_with_instructions(
                    &raw mut jit_allocation,
                    Vector::<u8>::with_data(code_start, WasmCode::instructions(code).size()),
                    WasmCode::reloc_info(code),
                    (code_start as usize).wrapping_add(WasmCode::constant_pool_offset(code) as usize),
                    mask
                )
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(iter as *const RelocIteratorBase<WritableRelocInfo>) {
                let mode = RelocInfo::rmode(RelocIteratorBase::<RelocInfo>::rinfo(
                    orig_iter as *mut RelocIteratorBase<RelocInfo>,
                ));
                match mode {
                    RelocInfoMode::WASM_CALL => {
                        let orig_target = RelocInfo::wasm_call_address(RelocIteratorBase::<RelocInfo>::rinfo(
                            orig_iter as *mut RelocIteratorBase<RelocInfo>,
                        ));
                        let tag =
                            NativeModule::get_function_index_from_jump_table_slot((*this).native_module, orig_target);
                        set_wasm_callee_tag(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            tag,
                        );
                    }
                    RelocInfoMode::WASM_STUB_CALL => {
                        let target = RelocInfo::wasm_stub_call_address(RelocIteratorBase::<RelocInfo>::rinfo(
                            orig_iter as *mut RelocIteratorBase<RelocInfo>,
                        ));
                        let tag = NativeModule::get_builtin_in_jumptable_slot((*this).native_module, target) as u32;
                        set_wasm_callee_tag(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            tag,
                        );
                    }
                    RelocInfoMode::WASM_CANONICAL_SIG_ID => {
                        let canonical_sig_id = RelocInfo::wasm_canonical_sig_id(RelocIteratorBase::<RelocInfo>::rinfo(
                            orig_iter as *mut RelocIteratorBase<RelocInfo>,
                        ));
                        let module_local_sig_id =
                            Self::canonical_sig_id_to_module_local_type_id(this, canonical_sig_id);
                        WritableRelocInfo::set_wasm_canonical_sig_id(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            module_local_sig_id,
                        );
                    }
                    RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY => {
                        let target = RelocInfo::wasm_code_pointer_table_entry(RelocIteratorBase::<RelocInfo>::rinfo(
                            orig_iter as *mut RelocIteratorBase<RelocInfo>,
                        ));
                        let function_index =
                            *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>>>::at::<
                                WasmCodePointer,
                                u32,
                                RawHashSetIteratorWasmCodePointer,
                                (),
                                Hash<WasmCodePointer>,
                            >(
                                function_index_map
                                    as *const raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>>>,
                                &raw const target,
                            );
                        WritableRelocInfo::set_wasm_code_pointer_table_entry(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            WasmCodePointer::with_value(function_index),
                            ICacheFlushMode::SKIP_ICACHE_FLUSH,
                        );
                    }
                    RelocInfoMode::WASM_CODE_POINTER => {
                        WritableRelocInfo::set_wasm_code_pointer(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            0,
                        );
                    }
                    RelocInfoMode::EXTERNAL_REFERENCE => {
                        let orig_target = RelocInfo::target_external_reference(RelocIteratorBase::<RelocInfo>::rinfo(
                            orig_iter as *mut RelocIteratorBase<RelocInfo>,
                        ));
                        let ext_ref_tag =
                            ExternalReferenceList::tag_from_address(ExternalReferenceList::get(), orig_target);
                        set_wasm_callee_tag(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            ext_ref_tag,
                        );
                    }
                    RelocInfoMode::INTERNAL_REFERENCE | RelocInfoMode::INTERNAL_REFERENCE_ENCODED => {
                        let orig_target = RelocInfo::target_internal_reference(RelocIteratorBase::<RelocInfo>::rinfo(
                            orig_iter as *mut RelocIteratorBase<RelocInfo>,
                        ));
                        let offset = orig_target.wrapping_sub(WasmCode::instruction_start(code));
                        Assembler::deserialization_set_target_internal_reference_at(
                            RelocInfo::pc(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ) as *const RelocInfo),
                            offset,
                            &raw mut jit_allocation,
                        );
                    }
                    _ => {
                        unreachable!();
                    }
                }
                RelocIteratorBase::<WritableRelocInfo>::next(iter as *mut RelocIteratorBase<WritableRelocInfo>);
                RelocIteratorBase::<RelocInfo>::next(orig_iter as *mut RelocIteratorBase<RelocInfo>);
            }
        }
        // If we copied to an aligned buffer, copy code into serialized buffer.
        if code_start != serialized_code_start {
            rt::memcpy(serialized_code_start as *mut rt::c_void, code_start as *const rt::c_void, code_size);
        }
        (*this).total_written_code = (*this).total_written_code.wrapping_add(code_size);
    }

    pub unsafe fn write_tiering_budget(this: *mut Self, writer: *mut Writer) {
        let mut i: usize = 0;
        while i < (*NativeModule::module((*this).native_module)).num_declared_functions as usize {
            Writer::write_u32(
                writer,
                &__atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
                    &raw const (*NativeModule::tiering_budget_array((*this).native_module).add(i)).base.base,
                    MEMORY_ORDER_RELAXED,
                ),
            );
            i += 1;
        }
    }

    pub unsafe fn canonical_sig_id_to_module_local_type_id(this: *mut Self, canonical_sig_id: u32) -> u32 {
        if UnorderedMapU32U32::empty(&raw const (*this).canonical_sig_ids_to_module_local_ids) {
            let module = NativeModule::module((*this).native_module);
            let num_types = vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*module).types);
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
                    UnorderedMapU32U32::emplace_u32_2(
                        &raw mut (*this).canonical_sig_ids_to_module_local_ids,
                        &mut make_pair::<u32, u32>(canonical_id.base.index, local_id),
                    );
                }
                local_id = local_id.wrapping_add(1);
            }
        }
        let it = UnorderedMapU32U32::find_mut(
            &raw mut (*this).canonical_sig_ids_to_module_local_ids,
            &raw const canonical_sig_id,
        );
        (*it.arrow()).second
    }

    pub unsafe fn translate_effect_handlers_to_module_relative(
        ret: *mut UniqueArray<u8>,
        this: *mut Self,
        effect_handlers: ConstVector<u8>,
    ) {
        translate_effect_handlers_table(ret, effect_handlers, move |sig: u32| {
            Self::canonical_sig_id_to_module_local_type_id(this, sig)
        });
    }

    pub unsafe fn write(this: *mut Self, writer: *mut Writer) -> bool {
        (*this).write_called = true;
        let mut total_code_size: usize = 0;
        for code in rt::values((*this).code_table.begin(), (*this).code_table.end()) {
            if !code.is_null()
                && matches!(WasmCode::tier(code), ExecutionTier::Turbofan)
                && !V8_FLAGS.wasm_code_coverage.to_bool()
            {
                total_code_size = total_code_size.wrapping_add(WasmCode::instructions(code).size());
            }
        }
        Self::write_header(this, writer, total_code_size);
        rt::object!(
            FlatHashMapU32WasmCodePointer,
            function_index_map = NativeModule::create_indirect_call_target_to_function_index_map((*this).native_module)
        );
        for code in rt::values((*this).code_table.begin(), (*this).code_table.end()) {
            Self::write_code(this, code, writer, function_index_map);
        }
        // No TurboFan-compiled functions in jitless mode.
        if !FlagValues::WASM_JITLESS.to_bool() && !V8_FLAGS.wasm_code_coverage.to_bool() {
            // If not a single function was written, serialization was not successful.
            if (*this).num_turbofan_functions == 0 {
                return false;
            }
        }
        // Make sure that the serialized total code size was correct.
        check_eq_3!((*this).total_written_code, total_code_size, c"total_written_code_ == total_code_size");
        Self::write_tiering_budget(this, writer);
        true
    }
}

impl WasmSerializer {
    pub unsafe fn construct(this: *mut Self, native_module: *mut NativeModule) {
        (*this).native_module = native_module;
        WasmCodeRefScope::construct(&raw mut (*this).code_ref_scope);
        (*this).code_table = vector::<*mut WasmCode, allocator<*mut WasmCode>>::new();
        (*this).import_statuses = vector::<WellKnownImport, allocator<WellKnownImport>>::new();
        {
            rt::temp!(t, PairWasmCodeVector);
            NativeModule::snapshot_code_table(t.p(), native_module);
            let a = t.live();
            TupleWasmCode::assign_pair(
                &mut tie::<
                    *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
                    *mut vector<WellKnownImport, allocator<WellKnownImport>>,
                    TupleWasmCode,
                >(&raw mut (*this).code_table, &raw mut (*this).import_statuses),
                a,
            );
        }
    }

    /// Measure the required buffer size needed for serialization.
    pub unsafe fn get_serialized_native_module_size(this: *const Self) -> usize {
        rt::object!(
            serializer = NativeModuleSerializer::construct(
                (*this).native_module,
                vector_of_2::<
                    *const vector<*mut WasmCode, allocator<*mut WasmCode>>,
                    ConstVector<*mut WasmCode>,
                    *const *mut WasmCode,
                    vector<*mut WasmCode, allocator<*mut WasmCode>>,
                >(&raw const (*this).code_table),
                vector_of_2::<
                    *const vector<WellKnownImport, allocator<WellKnownImport>>,
                    ConstVector<WellKnownImport>,
                    *const WellKnownImport,
                    vector<WellKnownImport, allocator<WellKnownImport>>,
                >(&raw const (*this).import_statuses)
            )
        );
        NativeModuleSerializer::measure(serializer)
    }

    /// Serialize the {NativeModule} into the provided {buffer}. Returns true on
    /// success and false if the given buffer it too small for serialization.
    pub unsafe fn serialize_native_module(this: *const Self, buffer: Vector<u8>) -> bool {
        rt::object!(
            serializer = NativeModuleSerializer::construct(
                (*this).native_module,
                vector_of_2::<
                    *const vector<*mut WasmCode, allocator<*mut WasmCode>>,
                    ConstVector<*mut WasmCode>,
                    *const *mut WasmCode,
                    vector<*mut WasmCode, allocator<*mut WasmCode>>,
                >(&raw const (*this).code_table),
                vector_of_2::<
                    *const vector<WellKnownImport, allocator<WellKnownImport>>,
                    ConstVector<WellKnownImport>,
                    *const WellKnownImport,
                    vector<WellKnownImport, allocator<WellKnownImport>>,
                >(&raw const (*this).import_statuses)
            )
        );
        let measured_size = NativeModuleSerializer::measure(serializer);
        if buffer.size() < measured_size {
            return false;
        }
        let mut writer = Writer::new(buffer);
        write_header(
            &raw mut writer,
            NativeModule::enabled_features((*this).native_module),
            NativeModule::compile_imports((*this).native_module),
        );
        if !NativeModuleSerializer::write(serializer, &raw mut writer) {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializationUnit {
    pub src_code_buffer: ConstVector<u8>,
    pub code: unique_ptr<WasmCode, default_delete<WasmCode>>,
    pub jump_tables: JumpTablesRef,
}

impl DeserializationUnit {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            src_code_buffer: ConstVector::<u8>::new(),
            code: unique_ptr::<WasmCode, default_delete<WasmCode>>::new(),
            jump_tables: JumpTablesRef::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            src_code_buffer: (*other).src_code_buffer,
            code: unique_ptr::<WasmCode, default_delete<WasmCode>>::new_move(&raw mut (*other).code),
            jump_tables: (*other).jump_tables,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).src_code_buffer = (*other).src_code_buffer;
        unique_ptr::<WasmCode, default_delete<WasmCode>>::assign_move_unique_ptr(
            &raw mut (*this).code,
            &raw mut (*other).code,
        );
        (*this).jump_tables = (*other).jump_tables;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<WasmCode, default_delete<WasmCode>>::destroy_2::<()>(&raw mut (*this).code);
    }
}

rt::forward!(DeserializationUnit as NewWithZone<*mut DeserializationUnit, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(DeserializationUnit as AssignMove<*mut DeserializationUnit, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(DeserializationUnit as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for DeserializationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializationUnit) { DeserializationUnit::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializationQueue {
    pub mutex: Mutex,
    pub queue: QueueDeserializationUnit,
}

impl DeserializationQueue {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).queue = QueueDeserializationUnit::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        QueueDeserializationUnit::destroy(&raw mut (*this).queue);
        Mutex::destroy(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, batch: *mut vector<DeserializationUnit, allocator<DeserializationUnit>>) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        QueueDeserializationUnit::emplace(&raw mut (*this).queue, batch);
    }

    #[inline]
    pub unsafe fn pop(ret: *mut vector<DeserializationUnit, allocator<DeserializationUnit>>, this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if QueueDeserializationUnit::empty(&raw const (*this).queue) {
            *ret = vector::<DeserializationUnit, allocator<DeserializationUnit>>::new();
            return;
        }
        *ret =
            vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(QueueDeserializationUnit::front::<
                21,
            >(
                &raw mut (*this).queue
            ));
        let _batch = rt::guard(ret);
        QueueDeserializationUnit::pop(&raw mut (*this).queue);
        core::mem::forget(_batch);
    }

    #[inline]
    pub unsafe fn pop_all(ret: *mut vector<DeserializationUnit, allocator<DeserializationUnit>>, this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if QueueDeserializationUnit::empty(&raw const (*this).queue) {
            *ret = vector::<DeserializationUnit, allocator<DeserializationUnit>>::new();
            return;
        }
        *ret =
            vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(QueueDeserializationUnit::front::<
                21,
            >(
                &raw mut (*this).queue
            ));
        let _units = rt::guard(ret);
        QueueDeserializationUnit::pop(&raw mut (*this).queue);
        while !QueueDeserializationUnit::empty(&raw const (*this).queue) {
            vector::<DeserializationUnit, allocator<DeserializationUnit>>::insert_copy_with_last_move_iterator(
                ret,
                __wrap_iter::<*const DeserializationUnit>::from_ptr(vector::<
                    DeserializationUnit,
                    allocator<DeserializationUnit>,
                >::end_mut(ret)),
                make_move_iterator::<DeserializationUnit>(
                    vector::<DeserializationUnit, allocator<DeserializationUnit>>::begin_mut(
                        QueueDeserializationUnit::front::<21>(&raw mut (*this).queue),
                    ),
                ),
                make_move_iterator::<DeserializationUnit>(
                    vector::<DeserializationUnit, allocator<DeserializationUnit>>::end_mut(
                        QueueDeserializationUnit::front::<21>(&raw mut (*this).queue),
                    ),
                ),
            );
            QueueDeserializationUnit::pop(&raw mut (*this).queue);
        }
        core::mem::forget(_units);
    }

    #[inline]
    pub unsafe fn num_batches(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        QueueDeserializationUnit::size(&raw const (*this).queue)
    }
}

impl rt::Destroy for DeserializationQueue {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializationQueue) { DeserializationQueue::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleDeserializer {
    pub native_module: *mut NativeModule,
    /// Updated in {read_code}.
    pub remaining_code_size: usize,
    pub current_code_space: Vector<u8>,
    pub current_jump_tables: JumpTablesRef,
    pub lazy_functions: vector<i32, allocator<i32>>,
    pub eager_functions: vector<i32, allocator<i32>>,
}

impl NativeModuleDeserializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).eager_functions);
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).lazy_functions);
    }

    #[inline]
    pub unsafe fn lazy_functions(this: *mut Self) -> ConstVector<i32> {
        vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut (*this).lazy_functions).to_i32_vector()
    }

    #[inline]
    pub unsafe fn eager_functions(this: *mut Self) -> ConstVector<i32> {
        vector_of::<vector<i32, allocator<i32>>, i32>(&raw mut (*this).eager_functions).to_i32_vector()
    }
}

impl rt::Destroy for NativeModuleDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeModuleDeserializer) { NativeModuleDeserializer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeCodeTask {
    pub base: JobTask,
    pub deserializer: *mut NativeModuleDeserializer,
    pub reloc_queue: *mut DeserializationQueue,
    pub publish_queue: DeserializationQueue,
    pub publishing: AtomicBool,
}

impl DeserializeCodeTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DeserializeCodeTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DESERIALIZE_CODE_TASK_VTABLE);
        DeserializationQueue::destroy(&raw mut (*this).publish_queue);
        JobTask::destroy(this as *mut JobTask);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(DeserializeCodeTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DeserializeCodeTask {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        deserializer: *mut NativeModuleDeserializer,
        reloc_queue: *mut DeserializationQueue,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = rt::table!(DESERIALIZE_CODE_TASK_VTABLE);
        (*this).deserializer = deserializer;
        (*this).reloc_queue = reloc_queue;
        DeserializationQueue::construct(&raw mut (*this).publish_queue);
        (*this).publishing = AtomicBool::from_d(false);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let mut finished = false;
        while !finished {
            // Repeatedly publish everything that was copied already.
            finished = Self::try_publishing(this, delegate);
            let mut batch = rt::room!(vector<DeserializationUnit, allocator<DeserializationUnit>>);
            DeserializationQueue::pop(&raw mut batch, (*this).reloc_queue);
            let _batch = rt::guard(&raw mut batch);
            if vector::<DeserializationUnit, allocator<DeserializationUnit>>::empty(&raw const batch) {
                break;
            }
            for unit in rt::each(
                vector::<DeserializationUnit, allocator<DeserializationUnit>>::begin_mut(&raw mut batch).__i,
                vector::<DeserializationUnit, allocator<DeserializationUnit>>::end_mut(&raw mut batch).__i,
            ) {
                NativeModuleDeserializer::copy_and_relocate((*this).deserializer, unit);
            }
            DeserializationQueue::add(
                &raw mut (*this).publish_queue,
                &mut rt::scoped(vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(
                    &raw mut batch,
                ))
                .0,
            );
            JobDelegate::notify_concurrency_increase(delegate);
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, p1: usize) -> usize {
        // Number of copy&reloc batches, plus 1 if there is also something to
        // publish.
        let publish = __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).publishing.base,
            MEMORY_ORDER_RELAXED,
        ) == false
            && DeserializationQueue::num_batches(&raw const (*this).publish_queue) > 0;
        DeserializationQueue::num_batches((*this).reloc_queue).wrapping_add(if publish { 1i32 } else { 0i32 } as usize)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn try_publishing(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        // Publishing is sequential, so only start publishing if no one else is.
        if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &raw mut (*this).publishing.base,
            true,
            MEMORY_ORDER_RELAXED,
        ) {
            return false;
        }
        rt::object!(code_scope = WasmCodeRefScope::construct());
        loop {
            let mut yield_ = false;
            while !yield_ {
                let mut to_publish = rt::room!(vector<DeserializationUnit, allocator<DeserializationUnit>>);
                DeserializationQueue::pop_all(&raw mut to_publish, &raw mut (*this).publish_queue);
                let _to_publish = rt::guard(&raw mut to_publish);
                if vector::<DeserializationUnit, allocator<DeserializationUnit>>::empty(&raw const to_publish) {
                    break;
                }
                NativeModuleDeserializer::publish(
                    (*this).deserializer,
                    &mut rt::scoped(vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(
                        &raw mut to_publish,
                    ))
                    .0,
                );
                yield_ = JobDelegate::should_yield(delegate);
            }
            __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
                &raw mut (*this).publishing.base,
                false,
                MEMORY_ORDER_RELAXED,
            );
            if yield_ {
                return true;
            }
            // After finishing publishing, check again if new work arrived in the mean
            // time. If so, continue publishing.
            if DeserializationQueue::num_batches(&raw const (*this).publish_queue) == 0 {
                break;
            }
            if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
                &raw mut (*this).publishing.base,
                true,
                MEMORY_ORDER_RELAXED,
            ) {
                break;
            }
            // We successfully reset {publishing} from {false} to {true}.
        }
        false
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeCodeTaskVtable {
    pub destroy: unsafe fn(*mut DeserializeCodeTask),
    pub delete: unsafe fn(*mut DeserializeCodeTask),
    pub run: unsafe fn(*mut DeserializeCodeTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const DeserializeCodeTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static DESERIALIZE_CODE_TASK_VTABLE: rt::Const<(rt::VTable<DeserializeCodeTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializeCodeTaskVtable {
            destroy: DeserializeCodeTask::destroy,
            delete: |p0| unsafe {
                DeserializeCodeTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: DeserializeCodeTask::run,
            get_max_concurrency: DeserializeCodeTask::get_max_concurrency,
        },
    },));

impl NativeModuleDeserializer {
    pub unsafe fn construct(this: *mut Self, native_module: *mut NativeModule) {
        (*this).native_module = native_module;
        (*this).remaining_code_size = 0;
        (*this).current_code_space = Vector::<u8>::new();
        (*this).current_jump_tables = JumpTablesRef::new();
        (*this).lazy_functions = vector::<i32, allocator<i32>>::new();
        (*this).eager_functions = vector::<i32, allocator<i32>>::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read(this: *mut Self, reader: *mut Reader) {
        Self::read_header(this, reader);
        let total_fns = NativeModule::num_functions((*this).native_module);
        let first_wasm_fn = NativeModule::num_imported_functions((*this).native_module);
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        rt::object!(reloc_queue = DeserializationQueue::construct());
        // Create a new job without any workers; those are spawned on
        // {notify_concurrency_increase}.
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = Platform::create_job(V8::get_current_platform(), TaskPriority::UserVisible, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>>, DeserializeCodeTask>(&mut rt::scoped(make_unique_deserialize_code_task(this, reloc_queue)).0), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_237_VALUE.p() })));
        // Choose a batch size such that we do not create too small batches (>=100k
        // code bytes), but also not too many (<=100 batches).
        let min_batch_size_in_bytes: usize = 100000;
        let batch_limit = min_batch_size_in_bytes.max((*this).remaining_code_size / 100);
        rt::scoped!(vector<DeserializationUnit, allocator<DeserializationUnit>>, batch = vector::<DeserializationUnit, allocator<DeserializationUnit>>::new());
        let mut batch_size: usize = 0;
        for i in first_wasm_fn..total_fns {
            rt::scoped!(DeserializationUnit, unit = Self::read_code(this, i as i32, reader));
            if !unit.code.to_bool() {
                continue;
            }
            batch_size = batch_size.wrapping_add(WasmCode::instructions(unit.code.arrow()).size());
            vector::<DeserializationUnit, allocator<DeserializationUnit>>::emplace_back_12::<*mut DeserializationUnit>(
                &raw mut batch,
                &raw mut unit,
            );
            if batch_size >= batch_limit {
                DeserializationQueue::add(
                    reloc_queue,
                    &mut rt::scoped(vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(
                        &raw mut batch,
                    ))
                    .0,
                );
                batch_size = 0;
                JobHandle::notify_concurrency_increase(job_handle.arrow());
            }
        }
        // We should have read the expected amount of code now, and should have fully
        // utilized the allocated code space.
        if !vector::<DeserializationUnit, allocator<DeserializationUnit>>::empty(&raw const batch) {
            DeserializationQueue::add(
                reloc_queue,
                &mut rt::scoped(vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(
                    &raw mut batch,
                ))
                .0,
            );
            JobHandle::notify_concurrency_increase(job_handle.arrow());
        }
        // Wait for all tasks to finish, while participating in their work.
        JobHandle::join(job_handle.arrow());
        Self::read_tiering_budget(this, reader);
        // Hard fail if there's additional data. We assume that embedders pass valid
        // bytes, as we can only check very few things about it anyway.
        let _cmp = cmp_eq_impl_i32_usize(0, Reader::current_size(reader));
        rt::check!(_cmp, v8_fatal, c"0 == reader->current_size()");
    }

    pub unsafe fn read_header(this: *mut Self, reader: *mut Reader) {
        let detected_features = WasmDetectedFeatures::from_wasm_detected_feature(
            EnumSet::<WasmDetectedFeature, usize>::from_integral(Reader::read_usize(reader)),
        );
        // Ignore the return value of update_detected_features; all features will be
        // published after deserialization anyway.
        use_!(Use::new::<WasmDetectedFeatures>(&mut CompilationState::update_detected_features(
            NativeModule::compilation_state((*this).native_module),
            detected_features
        )));
        (*this).remaining_code_size = Reader::read_usize(reader);
        let imported = (*NativeModule::module((*this).native_module)).num_imported_functions;
        if imported > 0 {
            let well_known_imports = Reader::read_vector::<WellKnownImport>(reader, imported as usize);
            WellKnownImportsList::initialize_well_known_import(
                &raw mut (*(NativeModule::module((*this).native_module) as *mut WasmModule))
                    .type_feedback
                    .well_known_imports,
                well_known_imports,
            );
        }
    }

    pub unsafe fn read_code(this: *mut Self, fn_index: i32, reader: *mut Reader) -> DeserializationUnit {
        let code_kind = Reader::read_u8(reader);
        if code_kind == LAZY_FUNCTION {
            vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).lazy_functions, fn_index);
            return DeserializationUnit {
                src_code_buffer: ConstVector::<u8>::new(),
                code: unique_ptr::<WasmCode, default_delete<WasmCode>>::new(),
                jump_tables: JumpTablesRef { jump_table_start: NULL_ADDRESS, far_jump_table_start: NULL_ADDRESS },
            };
        }
        if code_kind == EAGER_FUNCTION {
            vector::<i32, allocator<i32>>::push_back_copy(&raw mut (*this).eager_functions, fn_index);
            return DeserializationUnit {
                src_code_buffer: ConstVector::<u8>::new(),
                code: unique_ptr::<WasmCode, default_delete<WasmCode>>::new(),
                jump_tables: JumpTablesRef { jump_table_start: NULL_ADDRESS, far_jump_table_start: NULL_ADDRESS },
            };
        }
        let constant_pool_offset = Reader::read_i32(reader);
        let safepoint_table_offset = Reader::read_i32(reader);
        let handler_table_offset = Reader::read_i32(reader);
        let code_comment_offset = Reader::read_i32(reader);
        let jump_table_info_offset = Reader::read_i32(reader);
        let unpadded_binary_size = Reader::read_i32(reader);
        let stack_slot_count = Reader::read_i32(reader);
        let ool_spill_count = Reader::read_i32(reader);
        let tagged_parameter_slots = Reader::read_u32(reader);
        let code_size = Reader::read_u32(reader);
        let reloc_size = Reader::read_u32(reader);
        let source_position_size = Reader::read_u32(reader);
        let inlining_position_size = Reader::read_u32(reader);
        let deopt_data_size = Reader::read_u32(reader);
        // TODO(mliedtke): trapping_instructions_data is the first part of the
        // meta_data array. Ideally the sizes would be in the same order...
        let trapping_instructions_size = Reader::read_u32(reader);
        let effect_handlers_size = Reader::read_u32(reader);
        let kind = Reader::read_wasm_code_kind(reader);
        let tier = Reader::read_execution_tier(reader);
        if (*this).current_code_space.size() < code_size as usize {
            // Allocate the next code space. Don't allocate more than 90% of
            // {kMaxCodeSpaceSize}, to leave some space for jump tables.
            // Perform the division first to avoid overflow.
            let max_reservation =
                round_up(V8_FLAGS.wasm_max_code_space_size_mb.to_u32().wrapping_mul(MB as u32) / 10 * 9) as usize;
            let code_space_size = max_reservation.min((*this).remaining_code_size);
            pair { first: (*this).current_code_space, second: (*this).current_jump_tables } =
                NativeModule::allocate_for_deserialized_code((*this).native_module, code_space_size);
            let _cmp = cmp_le_impl_u32_usize(code_size, (*this).current_code_space.size());
            rt::check!(_cmp, v8_fatal, c"code_size <= current_code_space_.size()");
            check!((*this).current_jump_tables.is_valid(), c"current_jump_tables_.is_valid()");
        }
        let mut unit = DeserializationUnit::new();
        let _unit = rt::guard(&raw mut unit);
        unit.src_code_buffer = Reader::read_vector::<u8>(reader, code_size as usize);
        let reloc_info = Reader::read_vector::<u8>(reader, reloc_size as usize);
        let source_pos = Reader::read_vector::<u8>(reader, source_position_size as usize);
        let inlining_pos = Reader::read_vector::<u8>(reader, inlining_position_size as usize);
        let deopt_data = Reader::read_vector::<u8>(reader, deopt_data_size as usize);
        let trapping_instructions = Reader::read_vector::<u8>(reader, trapping_instructions_size as usize);
        let raw_effect_handlers = Reader::read_vector::<u8>(reader, effect_handlers_size as usize);
        rt::object!(
            UniqueArray<u8>,
            effect_handlers = Self::translate_effect_handlers_to_canonical(this, raw_effect_handlers)
        );
        let instructions = (*this).current_code_space.sub_vector(0, code_size as usize);
        Vector::<u8>::add_assign(&raw mut (*this).current_code_space, code_size as usize);
        (*this).remaining_code_size = (*this).remaining_code_size.wrapping_sub(code_size as usize);
        unique_ptr::<WasmCode, default_delete<WasmCode>>::assign_move_unique_ptr(
            &raw mut unit.code,
            &mut rt::scoped(NativeModule::add_deserialized_code(
                (*this).native_module,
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
                ConstVector::<u8>::from_span_2(<UniqueArray<u8>>::as_span(effect_handlers)),
            ))
            .0,
        );
        unit.jump_tables = (*this).current_jump_tables;
        core::mem::forget(_unit);
        unit
    }

    pub unsafe fn translate_effect_handlers_to_canonical(
        ret: *mut UniqueArray<u8>,
        this: *mut Self,
        effect_handlers: ConstVector<u8>,
    ) {
        translate_effect_handlers_table(ret, effect_handlers, move |sig: u32| {
            WasmModule::canonical_sig_id(
                NativeModule::module((*this).native_module),
                ModuleTypeIndex { base: TypeIndex { index: sig } },
            )
            .base
            .index
        });
    }

    pub unsafe fn copy_and_relocate(this: *mut Self, unit: *const DeserializationUnit) {
        rt::object!(
            WritableJitAllocation,
            jit_allocation = ThreadIsolation::register_jit_allocation(
                WasmCode::instructions((*unit).code.arrow()).begin() as usize,
                WasmCode::instructions((*unit).code.arrow()).size(),
                JitAllocationType::WasmCode,
                false
            )
        );
        WritableJitAllocation::copy_code(
            jit_allocation,
            0,
            (*unit).src_code_buffer.begin(),
            (*unit).src_code_buffer.size(),
        );
        // Relocate the code.
        let mask = RelocInfo::mode_mask(RelocInfoMode::WASM_CALL)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_STUB_CALL)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_CANONICAL_SIG_ID)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY)
            | RelocInfo::mode_mask(RelocInfoMode::WASM_CODE_POINTER)
            | RelocInfo::mode_mask(RelocInfoMode::EXTERNAL_REFERENCE)
            | RelocInfo::mode_mask(RelocInfoMode::INTERNAL_REFERENCE)
            | RelocInfo::mode_mask(RelocInfoMode::INTERNAL_REFERENCE_ENCODED);
        {
            rt::local!(
                iter = WritableRelocIterator::construct_with_instructions(
                    jit_allocation,
                    WasmCode::instructions((*unit).code.arrow()),
                    WasmCode::reloc_info((*unit).code.arrow()),
                    WasmCode::constant_pool((*unit).code.arrow()),
                    mask
                )
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(iter as *const RelocIteratorBase<WritableRelocInfo>) {
                let mode = RelocInfo::rmode(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                    iter as *mut RelocIteratorBase<WritableRelocInfo>,
                ) as *const RelocInfo);
                match mode {
                    RelocInfoMode::WASM_CALL => {
                        let tag = get_wasm_callee_tag(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                            iter as *mut RelocIteratorBase<WritableRelocInfo>,
                        ) as *mut RelocInfo);
                        let target = NativeModule::get_near_call_target_for_function(
                            (*this).native_module,
                            tag,
                            &raw const (*unit).jump_tables,
                        );
                        WritableRelocInfo::set_wasm_call_address(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            target,
                        );
                    }
                    RelocInfoMode::WASM_STUB_CALL => {
                        let tag = get_wasm_callee_tag(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                            iter as *mut RelocIteratorBase<WritableRelocInfo>,
                        ) as *mut RelocInfo);
                        let target = NativeModule::get_jump_table_entry_for_builtin(
                            (*this).native_module,
                            tag as Builtin,
                            &raw const (*unit).jump_tables,
                        );
                        WritableRelocInfo::set_wasm_stub_call_address(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            target,
                        );
                    }
                    RelocInfoMode::WASM_CANONICAL_SIG_ID => {
                        // This is intentional: in serialized code, we patched embedded
                        // canonical signature IDs with their module-specific equivalents,
                        // so although the accessor is called "wasm_canonical_sig_id()", what
                        // we get back is actually a module-specific signature ID, which we
                        // now need to translate back to a canonical ID.
                        let module_local_sig_id = ModuleTypeIndex {
                            base: TypeIndex {
                                index: RelocInfo::wasm_canonical_sig_id(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                    iter as *mut RelocIteratorBase<WritableRelocInfo>,
                                )
                                    as *const RelocInfo),
                            },
                        };
                        let canonical_sig_id = WasmModule::canonical_sig_id(
                            NativeModule::module((*this).native_module),
                            module_local_sig_id,
                        );
                        WritableRelocInfo::set_wasm_canonical_sig_id(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            canonical_sig_id.base.index,
                        );
                    }
                    RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY => {
                        let function_index =
                            RelocInfo::wasm_code_pointer_table_entry(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ) as *const RelocInfo)
                            .value() as usize;
                        let target = NativeModule::get_code_pointer_handle(
                            (*this).native_module,
                            checked_cast_u32_usize(function_index) as i32,
                        );
                        WritableRelocInfo::set_wasm_code_pointer_table_entry(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            target,
                            ICacheFlushMode::SKIP_ICACHE_FLUSH,
                        );
                    }
                    RelocInfoMode::WASM_CODE_POINTER => {
                        WritableRelocInfo::set_wasm_code_pointer(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            (*unit).code.get() as usize,
                        );
                    }
                    RelocInfoMode::EXTERNAL_REFERENCE => {
                        let tag = get_wasm_callee_tag(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                            iter as *mut RelocIteratorBase<WritableRelocInfo>,
                        ) as *mut RelocInfo);
                        let address = ExternalReferenceList::address_from_tag(ExternalReferenceList::get(), tag);
                        WritableRelocInfo::set_target_external_reference(
                            RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ),
                            address,
                            ICacheFlushMode::SKIP_ICACHE_FLUSH,
                        );
                    }
                    RelocInfoMode::INTERNAL_REFERENCE | RelocInfoMode::INTERNAL_REFERENCE_ENCODED => {
                        let offset =
                            RelocInfo::target_internal_reference(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ) as *mut RelocInfo);
                        let target = WasmCode::instruction_start((*unit).code.arrow()).wrapping_add(offset);
                        Assembler::deserialization_set_target_internal_reference_at(
                            RelocInfo::pc(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                                iter as *mut RelocIteratorBase<WritableRelocInfo>,
                            ) as *const RelocInfo),
                            target,
                            jit_allocation,
                        );
                    }
                    _ => {
                        unreachable!();
                    }
                }
                RelocIteratorBase::<WritableRelocInfo>::next(iter as *mut RelocIteratorBase<WritableRelocInfo>);
            }
        }
        // Finally, flush the icache for that code.
        flush_instruction_cache_void(
            WasmCode::instructions((*unit).code.arrow()).begin() as *mut rt::c_void,
            WasmCode::instructions((*unit).code.arrow()).size(),
        );
    }

    pub unsafe fn read_tiering_budget(this: *mut Self, reader: *mut Reader) {
        let size_of_tiering_budget =
            (*NativeModule::module((*this).native_module)).num_declared_functions as usize * size_of::<u32>();
        if size_of_tiering_budget > Reader::current_size(reader) {
            return;
        }
        let serialized_budget = Reader::read_vector::<u8>(reader, size_of_tiering_budget);
        rt::memcpy(
            NativeModule::tiering_budget_array((*this).native_module) as *mut rt::c_void,
            serialized_budget.begin() as *const rt::c_void,
            size_of_tiering_budget,
        );
    }

    pub unsafe fn publish(this: *mut Self, batch: *mut vector<DeserializationUnit, allocator<DeserializationUnit>>) {
        rt::scoped!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, codes = vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::new());
        vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::reserve_2(
            &raw mut codes,
            vector::<DeserializationUnit, allocator<DeserializationUnit>>::size(batch),
        );
        for unit in rt::each(
            vector::<DeserializationUnit, allocator<DeserializationUnit>>::begin_mut(batch).__i,
            vector::<DeserializationUnit, allocator<DeserializationUnit>>::end_mut(batch).__i,
        ) {
            // We serialized the code assumptions for well-known imports (see
            // {WasmSerializer::import_statuses}, so when publishing the deserialized
            // code here we do not need to pass any assumptions.
            vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::emplace_back_12::<*mut UnpublishedWasmCode>(
                &raw mut codes,
                &mut rt::scoped(UnpublishedWasmCode {
                    code: unique_ptr::<WasmCode, default_delete<WasmCode>>::new_move(&raw mut (*unit).code),
                    assumptions: unique_ptr::<AssumptionsJournal, default_delete<AssumptionsJournal>>::with_p(
                        *NO_ASSUMPTIONS.p(),
                    ),
                    for_deopt: false,
                })
                .0,
            );
        }
        rt::object!(
            vector<*mut WasmCode, allocator<*mut WasmCode>>,
            published_codes = NativeModule::publish_code_vector(
                (*this).native_module,
                vector_of::<vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, UnpublishedWasmCode>(
                    &raw mut codes
                )
            )
        );
        for wasm_code in rt::values(
            vector::<*mut WasmCode, allocator<*mut WasmCode>>::begin_mut(published_codes).__i,
            vector::<*mut WasmCode, allocator<*mut WasmCode>>::end_mut(published_codes).__i,
        ) {
            WasmCode::maybe_print(wasm_code);
            WasmCode::validate(wasm_code);
        }
    }
}

pub unsafe fn header_matches(
    data: ConstVector<u8>,
    enabled_features: WasmEnabledFeatures,
    compile_imports: *const CompileTimeImports,
) -> bool {
    let header_size = measure_header(compile_imports);
    if data.size() < header_size {
        return false;
    }
    rt::object!(SmallVector<u8, 32>, current_header = <SmallVector<u8, 32>>::construct_with_size::<{ INLINE_SIZE_32 }>(header_size, rt::zeroed!(allocator<u8>)));
    let mut writer = Writer::new(vector_of::<SmallVector<u8, 32>, u8>(current_header));
    write_header(&raw mut writer, enabled_features, compile_imports);
    vector_of::<SmallVector<u8, 32>, u8>(current_header).eq_as(data.sub_vector(0, header_size))
}

pub unsafe fn deserialize_native_module(
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    data: ConstVector<u8>,
    wire_bytes_vec: *mut UniqueArray<u8, *const u8>,
    compile_imports: *const CompileTimeImports,
    source_url: string_view,
) -> MaybeDirectHandle<WasmModuleObject> {
    if !is_wasm_codegen_allowed(isolate, DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate))) {
        return MaybeDirectHandle::new();
    }
    if !header_matches(data, enabled_features, compile_imports) {
        return MaybeDirectHandle::new();
    }
    let mut detected_features = WasmDetectedFeatures::new();
    rt::object!(
        Result<shared_ptr<WasmModule>>,
        decode_result = decode_wasm_module_isolate(
            isolate,
            enabled_features,
            ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(wire_bytes_vec)),
            false,
            DecodingMethod::Deserialize,
            &raw mut detected_features
        )
    );
    // The wire bytes were previously considered valid for the same enabled
    // features (checked above).
    check!(!Result::<shared_ptr<WasmModule>>::failed(decode_result), c"!decode_result.failed()");
    rt::scoped!(
        shared_ptr<WasmModule>,
        module = <shared_ptr<WasmModule>>::new_move(Result::<shared_ptr<WasmModule>>::value_move(decode_result))
    );
    rt::check!(!eq_x::<WasmModule>(module, std::ptr::null_mut::<rt::c_void>()), v8_fatal, c"(module) != nullptr");
    let wasm_engine = get_wasm_engine();
    rt::scoped!(
        shared_ptr<NativeModule>,
        shared_native_module = WasmEngine::maybe_get_native_module(
            wasm_engine,
            ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(wire_bytes_vec)),
            enabled_features,
            compile_imports
        )
    );
    if shared_native_module.to_bool() {
        // For consistency, take ownership of the passed `wire_bytes_vec` also when
        // taking a module from cache.
        &mut rt::scoped(UniqueArray::<u8, *const u8>::release_data(wire_bytes_vec)).0
            as *mut UniquePtrArray_2<[u8; 0], *const u8>;
        WasmEngine::use_native_module_in_isolate(wasm_engine, shared_native_module.get(), isolate);
    } else {
        let code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
        <shared_ptr<NativeModule>>::assign_move(
            &raw mut shared_native_module,
            &mut rt::scoped(WasmEngine::new_native_module(
                wasm_engine,
                isolate,
                enabled_features,
                detected_features,
                &mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0,
                shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr(&raw mut module),
                code_size_estimate,
            ))
            .0,
        );
        // We have to assign a compilation ID here, as it is required for a
        // potential re-compilation, e.g. triggered by
        // {enter_debugging_for_isolate}. The value is -2 so that it is different
        // than the compilation ID of actual compilations, and also different than
        // the sentinel value of the CompilationState.
        CompilationState::set_compilation_id(NativeModule::compilation_state(shared_native_module.arrow()), -2);
        {
            rt::temp!(t, UniqueArray<u8, *const u8>);
            NativeModule::set_wire_bytes(shared_native_module.arrow(), {
                UniqueArray::<u8, *const u8>::construct(t.p(), wire_bytes_vec);
                t.live()
            });
        }
        rt::object!(deserializer = NativeModuleDeserializer::construct(shared_native_module.get()));
        let mut reader = Reader::new(data.add(measure_header(compile_imports)));
        NativeModuleDeserializer::read(deserializer, &raw mut reader);
        CompilationState::initialize_after_deserialization(
            NativeModule::compilation_state(shared_native_module.arrow()),
            NativeModuleDeserializer::lazy_functions(deserializer),
            NativeModuleDeserializer::eager_functions(deserializer),
        );
        // error
        &mut rt::scoped(WasmEngine::update_native_module_cache(
            wasm_engine,
            false,
            <shared_ptr<NativeModule>>::new_copy(shared_native_module),
            isolate,
        ))
        .0 as *mut shared_ptr<NativeModule>;
        // Now publish the full set of detected features (read during
        // deserialization, so potentially more than from decode_wasm_module above).
        detected_features =
            CompilationState::detected_features(NativeModule::compilation_state(shared_native_module.arrow()));
        publish_detected_features(detected_features, isolate, true);
    }
    let script = WasmEngine::get_or_create_script(wasm_engine, isolate, &raw const shared_native_module, source_url);
    let module_object = WasmModuleObject::make(isolate, script, MaybeDirectHandle::<Map>::new());
    // Finish the Wasm script now and make it public to the debugger.
    Debug::on_after_compile(Isolate::debug(isolate), script);
    // Log the code within the generated module for profiling.
    NativeModule::log_wasm_codes(shared_native_module.arrow(), isolate, script);
    MaybeDirectHandle::from_direct_handle(module_object)
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_serialization.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
