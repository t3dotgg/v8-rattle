// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-serialization.cc, src/wasm/wasm-serialization.h

use std::ptr;
use crate::include::v8_internal::{MB, NULL_ADDRESS};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{lower_bound_with_comp_2, sort_with_comp_ptr_2};
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
use crate::lib::iterator::{__wrap_iter, begin, end, make_move_iterator};
use crate::lib::memory::{allocator, default_delete, eq_value_ptrrtcvoid, shared_ptr, unique_ptr};
use crate::lib::ostream::{ostream, shl, shl_2};
use crate::lib::queue::QueueDeserializationUnit;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_860_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::lib::tuple::tie_with_2_args;
use crate::lib::unordered_map::{UnorderedMapU32U32, UnorderedMapU8};
use crate::lib::utility::{PairWasmCodeVector, make_pair, pair};
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, check_eq, check_eq_2, unreachable, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::memory::{
    read_unaligned_value, read_unaligned_value_execution_tier, read_unaligned_value_wasm_code_kind,
    write_unaligned_value,
};
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, vector_of, vector_of_string, vector_of_vector_2};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::codegen::reloc_info::{
    ICacheFlushMode, RelocInfo, RelocInfoMode, RelocIterator, WritableRelocInfo, WritableRelocIterator,
};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::common::globals::{UINT32_SIZE, WasmCodePointer};
use crate::src::copies::base::macros::round_up;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::copies::lib::memory::make_unique_deserialize_code_task;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::runtime::runtime::FunctionId;
use crate::src::snapshot::snapshot_data::MAGIC_NUMBER_STATIC;
use crate::src::trap_handler::trap_handler::is_trap_handler_enabled;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::version::Version;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::leb_helper::{LEBHelper, MAX_VAR_INT32_SIZE};
use crate::src::wasm::module_compiler::{initial_tiering_budget, publish_detected_features};
use crate::src::wasm::module_decoder::{DecodingMethod, decode_wasm_module_isolate};
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex};
use crate::src::wasm::wasm_code_manager::{
    JumpTablesRef, NO_ASSUMPTIONS, NativeModule, UnpublishedWasmCode, WasmCode, WasmCodeKind, WasmCodeManager,
    WasmCodeRefScope,
};
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{WasmModule, declared_function_index, is_wasm_codegen_allowed};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::wasm::wasm_result::Result;
use crate::src::wasm::wasm_tier::ExecutionTier;
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapU32WasmCodePointer};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use rt::{Place as _, Ptr, Text as _};

/// Support for serializing WebAssembly {NativeModule} objects. This class takes
/// a snapshot of the module state at instantiation, and other code that modifies
/// the module after that won't affect the serialized result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSerializer {
    pub native_module: Ptr<NativeModule>,
    /// The {WasmCodeRefScope} keeps the pointers in {code_table} alive.
    pub code_ref_scope: WasmCodeRefScope,
    pub code_table: vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
    pub import_statuses: vector<WellKnownImport, allocator<WellKnownImport>>,
}

impl WasmSerializer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.import_statuses.destroy();
        self.code_table.destroy();
        self.code_ref_scope.destroy();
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
    unsafe fn destroy(this: *mut WasmSerializer) { WasmSerializer::destroy(&*this) }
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
    pub start: Ptr<u8>,
    pub end: Ptr<u8>,
    pub pos: Ptr<u8>,
}

impl Writer {
    #[inline]
    pub unsafe fn new(buffer: Vector<u8>) -> Self {
        Self { start: buffer.begin(), end: buffer.end(), pos: buffer.begin() }
    }

    #[inline]
    pub unsafe fn current_location(&self) -> Ptr<u8> { self.pos }

    #[inline]
    pub unsafe fn current_size(&self) -> usize { rt::ptr_diff(self.end, self.pos) as usize }

    #[inline]
    pub unsafe fn current_buffer(&self) -> Vector<u8> {
        Vector::with_data(self.current_location(), self.current_size())
    }

    #[inline]
    pub unsafe fn write_i32(&self, value: Ptr<i32>) {
        // DCHECK_GE(current_size(), sizeof(T));
        write_unaligned_value(self.current_location().raw() as usize, *value);
        self.m().pos = self.pos.add(size_of::<i32>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 8>(t, Ptr::new(rt::literal(b"wrote: \0"))), *value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<i32>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    #[inline]
    pub unsafe fn write_u8(&self, value: Ptr<u8>) {
        // DCHECK_GE(current_size(), sizeof(T));
        write_unaligned_value(self.current_location().raw() as usize, *value);
        self.m().pos = self.pos.add(size_of::<u8>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 8>(t, Ptr::new(rt::literal(b"wrote: \0"))), *value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<u8>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    #[inline]
    pub unsafe fn write_u32(&self, value: Ptr<u32>) {
        // DCHECK_GE(current_size(), sizeof(T));
        write_unaligned_value(self.current_location().raw() as usize, *value);
        self.m().pos = self.pos.add(size_of::<u32>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 8>(t, Ptr::new(rt::literal(b"wrote: \0"))), *value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<u32>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    #[inline]
    pub unsafe fn write_usize(&self, value: Ptr<usize>) {
        // DCHECK_GE(current_size(), sizeof(T));
        write_unaligned_value(self.current_location().raw() as usize, *value);
        self.m().pos = self.pos.add(size_of::<usize>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 8>(t, Ptr::new(rt::literal(b"wrote: \0"))), *value),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<usize>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    #[inline]
    pub unsafe fn write_execution_tier(&self, value: Ptr<ExecutionTier>) {
        // DCHECK_GE(current_size(), sizeof(T));
        write_unaligned_value(self.current_location().raw() as usize, *value);
        self.m().pos = self.pos.add(size_of::<ExecutionTier>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 8>(t, Ptr::new(rt::literal(b"wrote: \0"))), *value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<ExecutionTier>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    #[inline]
    pub unsafe fn write_wasm_code_kind(&self, value: Ptr<WasmCodeKind>) {
        // DCHECK_GE(current_size(), sizeof(T));
        write_unaligned_value(self.current_location().raw() as usize, *value);
        self.m().pos = self.pos.add(size_of::<WasmCodeKind>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 8>(t, Ptr::new(rt::literal(b"wrote: \0"))), *value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<WasmCodeKind>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    #[inline]
    pub unsafe fn write_vector<T: Copy>(&self, v: Vector<T>)
    where
        Vector<u8>: Cast<T>,
    {
        let bytes = <Vector<u8> as Cast<T>>::cast(v);
        // DCHECK_GE(current_size(), bytes.size());
        if !bytes.empty() {
            rt::memcpy(self.current_location().cast::<rt::c_void>(), bytes.begin().cast::<rt::c_void>(), bytes.size());
            self.m().pos = self.pos.add(bytes.size());
        }
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 8>(
                shl_2(
                    shl::<_, 23>(
                        shl_2(shl::<_, 17>(t, Ptr::new(rt::literal(b"wrote vector of \0"))), v.size()),
                        Ptr::new(rt::literal(b" elements (total size \0")),
                    ),
                    bytes.size(),
                ),
                Ptr::new(rt::literal(b" bytes)\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    #[inline]
    pub unsafe fn skip(&self, size: usize) { self.m().pos = self.pos.add(size); }
}

pub trait Cast<S>: Sized {
    unsafe fn cast(input: Vector<S>) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reader {
    pub start: Ptr<u8>,
    pub end: Ptr<u8>,
    pub pos: Ptr<u8>,
}

impl Reader {
    #[inline]
    pub unsafe fn new(buffer: Vector<u8>) -> Self {
        Self { start: buffer.begin(), end: buffer.end(), pos: buffer.begin() }
    }

    #[inline]
    pub unsafe fn current_location(&self) -> Ptr<u8> { self.pos }

    #[inline]
    pub unsafe fn current_size(&self) -> usize { rt::ptr_diff(self.end, self.pos) as usize }

    #[inline]
    pub unsafe fn read_i32(&self) -> i32 {
        // DCHECK_GE(current_size(), sizeof(T));
        let value = read_unaligned_value::<i32>(self.current_location().raw() as usize);
        self.m().pos = self.pos.add(size_of::<i32>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 7>(t, Ptr::new(rt::literal(b"read: \0"))), value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<i32>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        value
    }

    #[inline]
    pub unsafe fn read_u8(&self) -> u8 {
        // DCHECK_GE(current_size(), sizeof(T));
        let value = read_unaligned_value::<u8>(self.current_location().raw() as usize);
        self.m().pos = self.pos.add(size_of::<u8>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 7>(t, Ptr::new(rt::literal(b"read: \0"))), value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<u8>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        value
    }

    #[inline]
    pub unsafe fn read_u32(&self) -> u32 {
        // DCHECK_GE(current_size(), sizeof(T));
        let value = read_unaligned_value::<u32>(self.current_location().raw() as usize);
        self.m().pos = self.pos.add(size_of::<u32>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 7>(t, Ptr::new(rt::literal(b"read: \0"))), value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<u32>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        value
    }

    #[inline]
    pub unsafe fn read_usize(&self) -> usize {
        // DCHECK_GE(current_size(), sizeof(T));
        let value = read_unaligned_value::<usize>(self.current_location().raw() as usize);
        self.m().pos = self.pos.add(size_of::<usize>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 7>(t, Ptr::new(rt::literal(b"read: \0"))), value),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<usize>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        value
    }

    #[inline]
    pub unsafe fn read_execution_tier(&self) -> ExecutionTier {
        // DCHECK_GE(current_size(), sizeof(T));
        let value = read_unaligned_value_execution_tier(self.current_location().raw() as usize);
        self.m().pos = self.pos.add(size_of::<ExecutionTier>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 7>(t, Ptr::new(rt::literal(b"read: \0"))), value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<ExecutionTier>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        value
    }

    #[inline]
    pub unsafe fn read_wasm_code_kind(&self) -> WasmCodeKind {
        // DCHECK_GE(current_size(), sizeof(T));
        let value = read_unaligned_value_wasm_code_kind(self.current_location().raw() as usize);
        self.m().pos = self.pos.add(size_of::<WasmCodeKind>());
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_2::<_, usize>(
                shl::<_, 9>(
                    shl_2(shl::<_, 7>(t, Ptr::new(rt::literal(b"read: \0"))), value as usize),
                    Ptr::new(rt::literal(b" sized: \0")),
                ),
                size_of::<WasmCodeKind>(),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        value
    }

    #[inline]
    pub unsafe fn read_vector<T: Copy>(&self, size: usize) -> Vector<T>
    where
        Vector<T>: Cast<u8>,
    {
        // DCHECK_GE(current_size(), size);
        let bytes = Vector::with_data(self.pos, size.wrapping_mul(size_of::<T>()));
        self.m().pos = self.pos.add(size.wrapping_mul(size_of::<T>()));
        if FlagValues::TRACE_WASM_SERIALIZATION.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(
                shl_2(
                    shl::<_, 14>(
                        shl_2::<_, usize>(
                            shl::<_, 19>(
                                shl_2(shl::<_, 16>(t, Ptr::new(rt::literal(b"read vector of \0"))), size),
                                Ptr::new(rt::literal(b" elements of size \0")),
                            ),
                            size_of::<T>(),
                        ),
                        Ptr::new(rt::literal(b" (total size \0")),
                    ),
                    size.wrapping_mul(size_of::<T>()),
                ),
                Ptr::new(rt::literal(b")\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        <Vector<T> as Cast<u8>>::cast(bytes)
    }
}

pub unsafe fn measure_header(compile_imports: Ptr<CompileTimeImports>) -> usize {
    // magic number, version hash, cpu features, flags
    // hash, enabled features (incl. trap handler)
    // length of constants_module.
    ((5 * UINT32_SIZE) as usize + size_of::<i32>() + size_of::<u32>())
        .wrapping_add(compile_imports.constants_module().size())
}

pub unsafe fn write_header(
    writer: Ptr<Writer>,
    enabled_features: WasmEnabledFeatures,
    compile_imports: Ptr<CompileTimeImports>,
) {
    // DCHECK_EQ(0, writer->bytes_written());
    writer.write_u32(MAGIC_NUMBER_STATIC.p());
    writer.write_u32(Ptr::to(&mut Version::hash()));
    writer.write_u32(Ptr::to(&mut CpuFeatures::supported_features().to_integral()));
    writer.write_u32(Ptr::to(&mut FlagList::hash()));
    // Code compiled for the trap handler relies on it for bounds and null checks,
    // and embedders enable the trap handler independently of the flags, so its
    // state is stored in the most significant bit of the enabled features.
    let trap_handler_bit: u32 = 1 << 31;
    let mut features = enabled_features.to_integral() as u32;
    if is_trap_handler_enabled() {
        features |= trap_handler_bit;
    }
    writer.write_u32(features.p());
    writer.write_i32(Ptr::to(&mut compile_imports.flags().to_integral()));
    let constants_module = compile_imports.constants_module();
    writer.write_u32(Ptr::to(&mut (constants_module.size() as u32)));
    writer.write_vector(vector_of_string(constants_module));
    // DCHECK_EQ(measure_header(compile_imports), writer->bytes_written());
}

/// On Intel, call sites are encoded as a displacement. For linking and for
/// serialization/deserialization, we want to store/retrieve a tag (the function
/// index). On Intel, that means accessing the raw displacement.
/// On ARM64, call sites are encoded as either a literal load or a direct branch.
/// Other platforms simply require accessing the target address.
pub unsafe fn set_wasm_callee_tag(rinfo: Ptr<WritableRelocInfo>, tag: u32) {
    rt::dcheck!(RelocInfo::has_target_address_address(&*rinfo));
    rt::dcheck!(!RelocInfo::is_compressed_embedded_object(RelocInfo::rmode(&*rinfo)));
    write_unaligned_value(rinfo.target_address_address(), tag);
}

// DCHECK(!RelocInfo::is_compressed_embedded_object(rinfo->rmode()));
pub unsafe fn get_wasm_callee_tag(rinfo: Ptr<RelocInfo>) -> u32 { read_unaligned_value(rinfo.target_address_address()) }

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
    pub unsafe fn tag_from_address(&self, ext_ref_address: usize) -> u32 {
        let tag_addr_less_than = move |tag: u32, searched_addr: usize| {
            *self.external_reference_by_tag.p().cast::<usize>().offset(tag as isize) < searched_addr
        };
        let it = lower_bound_with_comp_2(
            begin(self.tags_ordered_by_address.p()),
            end(self.tags_ordered_by_address.p()),
            ext_ref_address.p(),
            tag_addr_less_than,
        );
        // DCHECK_NE(std::end(tags_ordered_by_address), it);
        let tag = *it;
        rt::dcheck!(self.address_from_tag(tag) == ext_ref_address);
        tag
    }

    #[inline]
    // DCHECK_GT(NUM_EXTERNAL_REFERENCES, tag);
    pub unsafe fn address_from_tag(&self, tag: u32) -> usize {
        *self.external_reference_by_tag.p().cast::<usize>().offset(tag as isize)
    }

    #[inline]
    pub unsafe fn get() -> Ptr<Self> {
        if GET_LIST_GUARD.begin() {
            GET_LIST.p().construct();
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
    pub unsafe fn construct(&self) {
        self.m().external_reference_by_tag = [
            ExternalReference::abort_with_reason().address(),
            ExternalReference::abort_with_sandbox_violation().address(),
            ExternalReference::address_of_log_or_trace_osr().address(),
            ExternalReference::address_of_builtin_subclassing_flag().address(),
            ExternalReference::address_of_double_abs_constant().address(),
            ExternalReference::address_of_double_neg_constant().address(),
            ExternalReference::address_of_enable_experimental_regexp_engine().address(),
            ExternalReference::address_of_fp16_abs_constant().address(),
            ExternalReference::address_of_fp16_neg_constant().address(),
            ExternalReference::address_of_float_abs_constant().address(),
            ExternalReference::address_of_float_neg_constant().address(),
            ExternalReference::address_of_log10_offset_table().address(),
            ExternalReference::address_of_min_int().address(),
            ExternalReference::address_of_js_pr_3883_flag().address(),
            ExternalReference::address_of_mock_arraybuffer_allocator_flag().address(),
            ExternalReference::address_of_one_half().address(),
            ExternalReference::address_of_runtime_stats_flag().address(),
            ExternalReference::address_of_the_hole_nan().address(),
            ExternalReference::address_of_track_array_buffer_views_flag().address(),
            ExternalReference::address_of_uint32_bias().address(),
            ExternalReference::allocate_and_initialize_young_external_pointer_table_entry().address(),
            ExternalReference::baseline_pc_for_next_executed_bytecode().address(),
            ExternalReference::bytecode_size_table_address().address(),
            ExternalReference::check_object_type().address(),
            ExternalReference::compute_integer_hash().address(),
            ExternalReference::compute_output_frames_function().address(),
            ExternalReference::copy_fast_number_jsarray_elements_to_typed_array().address(),
            ExternalReference::copy_typed_array_elements_slice().address(),
            ExternalReference::copy_typed_array_elements_to_typed_array().address(),
            ExternalReference::cpu_features().address(),
            ExternalReference::debug_break_at_entry_function().address(),
            ExternalReference::debug_get_coverage_info_function().address(),
            ExternalReference::delete_handle_scope_extensions().address(),
            ExternalReference::ephemeron_key_write_barrier_function().address(),
            ExternalReference::get_date_field_function().address(),
            ExternalReference::get_or_create_hash_raw().address(),
            ExternalReference::gsab_byte_length().address(),
            ExternalReference::ieee754_fp64_to_fp16_raw_bits().address(),
            ExternalReference::ieee754_fp64_raw_bits_to_fp16_raw_bits_for_32bit_arch().address(),
            ExternalReference::ieee754_fp16_raw_bits_to_fp32_raw_bits().address(),
            ExternalReference::ieee754_acos_function().address(),
            ExternalReference::ieee754_acosh_function().address(),
            ExternalReference::ieee754_asin_function().address(),
            ExternalReference::ieee754_asinh_function().address(),
            ExternalReference::ieee754_atan_function().address(),
            ExternalReference::ieee754_atan2_function().address(),
            ExternalReference::ieee754_atanh_function().address(),
            ExternalReference::ieee754_cbrt_function().address(),
            ExternalReference::ieee754_cos_function().address(),
            ExternalReference::ieee754_cosh_function().address(),
            ExternalReference::ieee754_exp_function().address(),
            ExternalReference::ieee754_expm1_function().address(),
            ExternalReference::ieee754_log_function().address(),
            ExternalReference::ieee754_log10_function().address(),
            ExternalReference::ieee754_log1p_function().address(),
            ExternalReference::ieee754_log2_function().address(),
            ExternalReference::ieee754_pow_function().address(),
            ExternalReference::ieee754_sin_function().address(),
            ExternalReference::ieee754_sinh_function().address(),
            ExternalReference::ieee754_tan_function().address(),
            ExternalReference::ieee754_tanh_function().address(),
            ExternalReference::insert_remembered_set_function().address(),
            ExternalReference::invalidate_prototype_chains_function().address(),
            ExternalReference::invoke_accessor_getter_callback().address(),
            ExternalReference::invoke_named_interceptor_getter_callback().address(),
            ExternalReference::invoke_named_interceptor_setter_callback().address(),
            ExternalReference::invoke_function_callback_generic().address(),
            ExternalReference::invoke_function_callback_optimized().address(),
            ExternalReference::jsarray_array_join_concat_to_sequential_string().address(),
            ExternalReference::jsreceiver_create_identity_hash().address(),
            ExternalReference::libc_memchr_function().address(),
            ExternalReference::libc_memcpy_function().address(),
            ExternalReference::libc_memmove_function().address(),
            ExternalReference::libc_memset_function().address(),
            ExternalReference::relaxed_memcpy_function().address(),
            ExternalReference::relaxed_memmove_function().address(),
            ExternalReference::mod_two_doubles_operation().address(),
            ExternalReference::mutable_big_int_absolute_add_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_absolute_sub_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_absolute_mul_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_absolute_div_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_absolute_mod_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_bitwise_and_pp_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_bitwise_and_nn_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_bitwise_and_pn_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_bitwise_or_pp_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_bitwise_or_nn_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_bitwise_or_pn_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_bitwise_xor_pp_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_bitwise_xor_nn_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_bitwise_xor_pn_and_canonicalize_function().address(),
            ExternalReference::mutable_big_int_left_shift_and_canonicalize_function().address(),
            ExternalReference::big_int_right_shift_result_length_function().address(),
            ExternalReference::mutable_big_int_right_shift_and_canonicalize_function().address(),
            ExternalReference::new_deoptimizer_function().address(),
            ExternalReference::orderedhashmap_gethash_raw().address(),
            ExternalReference::printf_function().address(),
            ExternalReference::initialize_and_maybe_refill_math_random().address(),
            ExternalReference::search_string_raw_one_one().address(),
            ExternalReference::search_string_raw_one_two().address(),
            ExternalReference::search_string_raw_two_one().address(),
            ExternalReference::search_string_raw_two_two().address(),
            ExternalReference::string_write_to_flat_one_byte().address(),
            ExternalReference::string_write_to_flat_two_byte().address(),
            ExternalReference::additive_safe_int_feedback_flag().address(),
            ExternalReference::external_one_byte_string_get_chars().address(),
            ExternalReference::external_two_byte_string_get_chars().address(),
            ExternalReference::smi_lexicographic_compare_function().address(),
            ExternalReference::string_to_array_index_function().address(),
            ExternalReference::array_indexof_includes_smi_or_object().address(),
            ExternalReference::array_indexof_includes_double().address(),
            ExternalReference::has_unpaired_surrogate().address(),
            ExternalReference::replace_unpaired_surrogates().address(),
            ExternalReference::try_string_to_index_or_lookup_existing().address(),
            ExternalReference::string_table_lookup_existing().address(),
            ExternalReference::verify_skipped_trusted_write_barrier().address(),
            ExternalReference::verify_skipped_write_barrier().address(),
            ExternalReference::wasm_start_stack().address(),
            ExternalReference::wasm_suspender_has_js_frames().address(),
            ExternalReference::wasm_suspend_stack().address(),
            ExternalReference::wasm_resume_jspi_stack().address(),
            ExternalReference::wasm_resume_wasmfx_stack().address(),
            ExternalReference::wasm_suspend_wasmfx_stack().address(),
            ExternalReference::wasm_switch_wasmfx_stack().address(),
            ExternalReference::wasm_return_jspi_stack().address(),
            ExternalReference::wasm_return_wasmfx_stack().address(),
            ExternalReference::wasm_retire_stack().address(),
            ExternalReference::wasmfx_set_wasm_code().address(),
            ExternalReference::wasm_cont_bind().address(),
            ExternalReference::wasm_switch_to_the_central_stack().address(),
            ExternalReference::wasm_switch_from_the_central_stack().address(),
            ExternalReference::wasm_switch_to_the_central_stack_for_js().address(),
            ExternalReference::wasm_switch_from_the_central_stack_for_js().address(),
            ExternalReference::wasm_code_pointer_table().address(),
            ExternalReference::wasm_grow_stack().address(),
            ExternalReference::wasm_shrink_stack().address(),
            ExternalReference::wasm_f32_ceil().address(),
            ExternalReference::wasm_f32_floor().address(),
            ExternalReference::wasm_f32_nearest_int().address(),
            ExternalReference::wasm_f32_trunc().address(),
            ExternalReference::wasm_f64_ceil().address(),
            ExternalReference::wasm_f64_floor().address(),
            ExternalReference::wasm_f64_nearest_int().address(),
            ExternalReference::wasm_f64_trunc().address(),
            ExternalReference::wasm_float32_to_int64().address(),
            ExternalReference::wasm_float32_to_uint64().address(),
            ExternalReference::wasm_float32_to_int64_sat().address(),
            ExternalReference::wasm_float32_to_uint64_sat().address(),
            ExternalReference::wasm_float64_pow().address(),
            ExternalReference::wasm_float64_to_int64().address(),
            ExternalReference::wasm_float64_to_uint64().address(),
            ExternalReference::wasm_float64_to_int64_sat().address(),
            ExternalReference::wasm_float64_to_uint64_sat().address(),
            ExternalReference::wasm_float16_to_float32().address(),
            ExternalReference::wasm_float32_to_float16().address(),
            ExternalReference::wasm_int64_to_float32().address(),
            ExternalReference::wasm_int64_to_float64().address(),
            ExternalReference::wasm_uint64_to_float32().address(),
            ExternalReference::wasm_uint64_to_float64().address(),
            ExternalReference::wasm_word32_ctz().address(),
            ExternalReference::wasm_word32_popcnt().address(),
            ExternalReference::wasm_word32_rol().address(),
            ExternalReference::wasm_word32_ror().address(),
            ExternalReference::wasm_word64_rol().address(),
            ExternalReference::wasm_word64_ror().address(),
            ExternalReference::wasm_int128_add().address(),
            ExternalReference::wasm_int128_sub().address(),
            ExternalReference::wasm_int64_mul_wide_s().address(),
            ExternalReference::wasm_int64_mul_wide_u().address(),
            ExternalReference::wasm_word64_ctz().address(),
            ExternalReference::wasm_word64_popcnt().address(),
            ExternalReference::wasm_f64x2_ceil().address(),
            ExternalReference::wasm_f64x2_floor().address(),
            ExternalReference::wasm_f64x2_trunc().address(),
            ExternalReference::wasm_f64x2_nearest_int().address(),
            ExternalReference::wasm_f32x4_ceil().address(),
            ExternalReference::wasm_f32x4_floor().address(),
            ExternalReference::wasm_f32x4_trunc().address(),
            ExternalReference::wasm_f32x4_nearest_int().address(),
            ExternalReference::wasm_f16x8_abs().address(),
            ExternalReference::wasm_f16x8_neg().address(),
            ExternalReference::wasm_f16x8_sqrt().address(),
            ExternalReference::wasm_f16x8_ceil().address(),
            ExternalReference::wasm_f16x8_floor().address(),
            ExternalReference::wasm_f16x8_trunc().address(),
            ExternalReference::wasm_f16x8_nearest_int().address(),
            ExternalReference::wasm_f16x8_eq().address(),
            ExternalReference::wasm_f16x8_ne().address(),
            ExternalReference::wasm_f16x8_lt().address(),
            ExternalReference::wasm_f16x8_le().address(),
            ExternalReference::wasm_f16x8_add().address(),
            ExternalReference::wasm_f16x8_sub().address(),
            ExternalReference::wasm_f16x8_mul().address(),
            ExternalReference::wasm_f16x8_div().address(),
            ExternalReference::wasm_f16x8_min().address(),
            ExternalReference::wasm_f16x8_max().address(),
            ExternalReference::wasm_f16x8_pmin().address(),
            ExternalReference::wasm_f16x8_pmax().address(),
            ExternalReference::wasm_i16x8_sconvert_f16x8().address(),
            ExternalReference::wasm_i16x8_uconvert_f16x8().address(),
            ExternalReference::wasm_f16x8_sconvert_i16x8().address(),
            ExternalReference::wasm_f16x8_uconvert_i16x8().address(),
            ExternalReference::wasm_f32x4_promote_low_f16x8().address(),
            ExternalReference::wasm_f16x8_demote_f32x4_zero().address(),
            ExternalReference::wasm_f16x8_demote_f64x2_zero().address(),
            ExternalReference::wasm_f16x8_qfma().address(),
            ExternalReference::wasm_f16x8_qfms().address(),
            ExternalReference::wasm_data_drop().address(),
            ExternalReference::wasm_memory_init().address(),
            ExternalReference::wasm_memory_copy().address(),
            ExternalReference::wasm_memory_fill().address(),
            ExternalReference::wasm_array_copy().address(),
            ExternalReference::wasm_array_fill().address(),
            ExternalReference::wasm_string_to_f64().address(),
            ExternalReference::wasm_atomic_notify().address(),
            ExternalReference::wasm_waitqueue_notify().address(),
            ExternalReference::wasm_web_assembly_compile().address(),
            ExternalReference::wasm_web_assembly_exception_get_arg().address(),
            ExternalReference::wasm_web_assembly_exception_is().address(),
            ExternalReference::wasm_web_assembly_exception_get_stack().address(),
            ExternalReference::wasm_web_assembly_global_get_value().address(),
            ExternalReference::wasm_web_assembly_global_set_value().address(),
            ExternalReference::wasm_web_assembly_global_value_of().address(),
            ExternalReference::wasm_web_assembly_instance_get_exports().address(),
            ExternalReference::wasm_web_assembly_instantiate().address(),
            ExternalReference::wasm_web_assembly_memory_map_descriptor().address(),
            ExternalReference::wasm_web_assembly_memory_get_buffer().address(),
            ExternalReference::wasm_web_assembly_memory_grow().address(),
            ExternalReference::wasm_web_assembly_memory_map_descriptor_map().address(),
            ExternalReference::wasm_web_assembly_memory_map_descriptor_unmap().address(),
            ExternalReference::wasm_web_assembly_memory_to_fixed_length_buffer().address(),
            ExternalReference::wasm_web_assembly_memory_to_resizable_buffer().address(),
            ExternalReference::wasm_web_assembly_module_custom_sections().address(),
            ExternalReference::wasm_web_assembly_module_exports().address(),
            ExternalReference::wasm_web_assembly_module_imports().address(),
            ExternalReference::wasm_web_assembly_table_get().address(),
            ExternalReference::wasm_web_assembly_table_get_length().address(),
            ExternalReference::wasm_web_assembly_table_grow().address(),
            ExternalReference::wasm_web_assembly_table_set().address(),
            ExternalReference::wasm_web_assembly_validate().address(),
            ExternalReference::address_of_wasm_i8x16_swizzle_mask().address(),
            ExternalReference::address_of_wasm_i8x16_popcnt_mask().address(),
            ExternalReference::address_of_wasm_i8x16_splat_0x01().address(),
            ExternalReference::address_of_wasm_i8x16_splat_0x0f().address(),
            ExternalReference::address_of_wasm_i8x16_splat_0x33().address(),
            ExternalReference::address_of_wasm_i8x16_splat_0x55().address(),
            ExternalReference::address_of_wasm_i16x8_splat_0x0001().address(),
            ExternalReference::address_of_wasm_f64x2_convert_low_i32x4_u_int_mask().address(),
            ExternalReference::supports_simd_128_address().address(),
            ExternalReference::address_of_wasm_double_2_power_52().address(),
            ExternalReference::address_of_wasm_int32_max_as_double().address(),
            ExternalReference::address_of_wasm_uint32_max_as_double().address(),
            ExternalReference::address_of_wasm_int32_overflow_as_float().address(),
            ExternalReference::address_of_wasm_i32x8_int32_overflow_as_float().address(),
            ExternalReference::supports_cetss_address().address(),
            ExternalReference::write_barrier_marking_from_code_function().address(),
            ExternalReference::write_barrier_trusted_pointer_marking_from_code_function().address(),
            ExternalReference::write_barrier_shared_marking_from_code_function().address(),
            ExternalReference::shared_barrier_from_code_function().address(),
            ExternalReference::call_enqueue_microtask_function().address(),
            ExternalReference::call_enter_context_function().address(),
            ExternalReference::int64_mul_high_function().address(),
            ExternalReference::atomic_pair_load_function().address(),
            ExternalReference::atomic_pair_store_function().address(),
            ExternalReference::atomic_pair_add_function().address(),
            ExternalReference::atomic_pair_sub_function().address(),
            ExternalReference::atomic_pair_and_function().address(),
            ExternalReference::atomic_pair_or_function().address(),
            ExternalReference::atomic_pair_xor_function().address(),
            ExternalReference::atomic_pair_exchange_function().address(),
            ExternalReference::atomic_pair_compare_exchange_function().address(),
            ExternalReference::re_case_insensitive_compare_unicode().address(),
            ExternalReference::re_case_insensitive_compare_non_unicode().address(),
            ExternalReference::re_is_character_in_range_array().address(),
            ExternalReference::re_check_stack_guard_state().address(),
            ExternalReference::re_grow_stack().address(),
            ExternalReference::re_word_character_map().address(),
            ExternalReference::re_match_for_call_from_js().address(),
            ExternalReference::re_experimental_match_for_call_from_js().address(),
            ExternalReference::re_atom_exec_raw().address(),
            ExternalReference::re_split_cache_enter().address(),
            ExternalReference::allocate_regexp_result_vector().address(),
            ExternalReference::free_regexp_result_vector().address(),
            ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_shifts().address(),
            ExternalReference::typed_array_and_rab_gsab_typed_array_elements_kind_sizes().address(),
            ExternalReference::allocate_buffer().address(),
            ExternalReference::compare_operation_feedback_transition_table().address(),
            ExternalReference::compare_operation_feedback_encode_table().address(),
            ExternalReference::binary_operation_feedback_transition_table().address(),
            ExternalReference::binary_operation_feedback_encode_table().address(),
            ExternalReference::intl_convert_one_byte_to_lower().address(),
            ExternalReference::intl_to_latin1_lower_table().address(),
            ExternalReference::intl_ascii_collation_weights_l1().address(),
            ExternalReference::intl_ascii_collation_weights_l3().address(),
            ExternalReference::sandbox_base_address().address(),
            ExternalReference::sandbox_end_address().address(),
            ExternalReference::sandboxed_mode_pkey_mask_address().address(),
            ExternalReference::empty_backing_store_buffer().address(),
            ExternalReference::memory_chunk_metadata_table_address().address(),
            ExternalReference::create_function_id(FunctionId::DebugBreakOnBytecode).address(),
            ExternalReference::create_function_id(FunctionId::LoadLookupSlotForCall).address(),
            ExternalReference::create_function_id(FunctionId::ArrayIncludes_Slow).address(),
            ExternalReference::create_function_id(FunctionId::ArrayIndexOf).address(),
            ExternalReference::create_function_id(FunctionId::ArrayIsArray).address(),
            ExternalReference::create_function_id(FunctionId::ArraySpeciesConstructor).address(),
            ExternalReference::create_function_id(FunctionId::GrowArrayElements).address(),
            ExternalReference::create_function_id(FunctionId::IsArray).address(),
            ExternalReference::create_function_id(FunctionId::NewArray).address(),
            ExternalReference::create_function_id(FunctionId::NormalizeElements).address(),
            ExternalReference::create_function_id(FunctionId::TransitionElementsKind).address(),
            ExternalReference::create_function_id(FunctionId::TransitionElementsKindWithKind).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsLoad64).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsStore64).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsAdd).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsAnd).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsCompareExchange).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsExchange).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsNumWaitersForTesting).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsNumUnresolvedAsyncPromisesForTesting).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsOr).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsSub).address(),
            ExternalReference::create_function_id(FunctionId::AtomicsXor).address(),
            ExternalReference::create_function_id(FunctionId::SetAllowAtomicsWait).address(),
            ExternalReference::create_function_id(FunctionId::BigIntCompareToNumber).address(),
            ExternalReference::create_function_id(FunctionId::BigIntCompareToString).address(),
            ExternalReference::create_function_id(FunctionId::BigIntEqualToBigInt).address(),
            ExternalReference::create_function_id(FunctionId::BigIntEqualToNumber).address(),
            ExternalReference::create_function_id(FunctionId::BigIntEqualToString).address(),
            ExternalReference::create_function_id(FunctionId::BigIntExponentiate).address(),
            ExternalReference::create_function_id(FunctionId::BigIntToNumber).address(),
            ExternalReference::create_function_id(FunctionId::BigIntUnaryOp).address(),
            ExternalReference::create_function_id(FunctionId::ToBigInt).address(),
            ExternalReference::create_function_id(FunctionId::ToBigIntConvertNumber).address(),
            ExternalReference::create_function_id(FunctionId::ThrowConstructorNonCallableError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowNotSuperConstructor).address(),
            ExternalReference::create_function_id(FunctionId::ThrowStaticPrototypeError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowSuperAlreadyCalledError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowSuperNotCalled).address(),
            ExternalReference::create_function_id(FunctionId::ThrowUnsupportedSuperError).address(),
            ExternalReference::create_function_id(FunctionId::DefineClass).address(),
            ExternalReference::create_function_id(FunctionId::LoadFromSuper).address(),
            ExternalReference::create_function_id(FunctionId::LoadKeyedFromSuper).address(),
            ExternalReference::create_function_id(FunctionId::StoreKeyedToSuper).address(),
            ExternalReference::create_function_id(FunctionId::StoreToSuper).address(),
            ExternalReference::create_function_id(FunctionId::MapGrow).address(),
            ExternalReference::create_function_id(FunctionId::MapShrink).address(),
            ExternalReference::create_function_id(FunctionId::OrderedHashSetGrow).address(),
            ExternalReference::create_function_id(FunctionId::SetGrow).address(),
            ExternalReference::create_function_id(FunctionId::SetShrink).address(),
            ExternalReference::create_function_id(FunctionId::OrderedHashSetShrink).address(),
            ExternalReference::create_function_id(FunctionId::TheHole).address(),
            ExternalReference::create_function_id(FunctionId::WeakCollectionDelete).address(),
            ExternalReference::create_function_id(FunctionId::WeakCollectionSet).address(),
            ExternalReference::create_function_id(FunctionId::OrderedHashMapGrow).address(),
            ExternalReference::create_function_id(FunctionId::CompileOptimizedOSR).address(),
            ExternalReference::create_function_id(FunctionId::CompileOptimizedOSRFromMaglev).address(),
            ExternalReference::create_function_id(FunctionId::CompileOptimizedOSRFromMaglevInlined).address(),
            ExternalReference::create_function_id(FunctionId::LogOrTraceOptimizedOSREntry).address(),
            ExternalReference::create_function_id(FunctionId::CompileLazy).address(),
            ExternalReference::create_function_id(FunctionId::InstallBaselineCode).address(),
            ExternalReference::create_function_id(FunctionId::InstallSFICode).address(),
            ExternalReference::create_function_id(FunctionId::NotifyDeoptimized).address(),
            ExternalReference::create_function_id(FunctionId::ObserveNode).address(),
            ExternalReference::create_function_id(FunctionId::ResolvePossiblyDirectEval).address(),
            ExternalReference::create_function_id(FunctionId::VerifyType).address(),
            ExternalReference::create_function_id(FunctionId::CheckTurboshaftTypeOf).address(),
            ExternalReference::create_function_id(FunctionId::PatchCompareOpBaselineCode).address(),
            ExternalReference::create_function_id(FunctionId::PatchCompareOpBaselineCodeAndThrow).address(),
            ExternalReference::create_function_id(FunctionId::PatchBinopBaselineCode).address(),
            ExternalReference::create_function_id(FunctionId::PatchBinopBaselineCodeAndThrow).address(),
            ExternalReference::create_function_id(FunctionId::PatchUnaryOpBaselineCode).address(),
            ExternalReference::create_function_id(FunctionId::PatchUnaryOpBaselineCodeAndThrow).address(),
            ExternalReference::create_function_id(FunctionId::FunctionLogNextExecution).address(),
            ExternalReference::create_function_id(FunctionId::OptimizeMaglevEager).address(),
            ExternalReference::create_function_id(FunctionId::StartMaglevOptimizeJob).address(),
            ExternalReference::create_function_id(FunctionId::OptimizeTurbofanEager).address(),
            ExternalReference::create_function_id(FunctionId::StartTurbofanOptimizeJob).address(),
            ExternalReference::create_function_id(FunctionId::MarkLazyDeoptimizedOrFlushed).address(),
            ExternalReference::create_function_id(FunctionId::DateCurrentTime).address(),
            ExternalReference::create_function_id(FunctionId::ClearStepping).address(),
            ExternalReference::create_function_id(FunctionId::CollectGarbage).address(),
            ExternalReference::create_function_id(FunctionId::DebugAsyncFunctionSuspended).address(),
            ExternalReference::create_function_id(FunctionId::DebugBreakAtEntry).address(),
            ExternalReference::create_function_id(FunctionId::DebugCollectCoverage).address(),
            ExternalReference::create_function_id(FunctionId::DebugGetLoadedScriptIds).address(),
            ExternalReference::create_function_id(FunctionId::DebugOnFunctionCall).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrepareStepInSuspendedGenerator).address(),
            ExternalReference::create_function_id(FunctionId::DebugPromiseThen).address(),
            ExternalReference::create_function_id(FunctionId::DebugToggleBlockCoverage).address(),
            ExternalReference::create_function_id(FunctionId::DebugTogglePreciseCoverage).address(),
            ExternalReference::create_function_id(FunctionId::FunctionGetInferredName).address(),
            ExternalReference::create_function_id(FunctionId::GetBreakLocations).address(),
            ExternalReference::create_function_id(FunctionId::GetGeneratorScopeCount).address(),
            ExternalReference::create_function_id(FunctionId::GetGeneratorScopeDetails).address(),
            ExternalReference::create_function_id(FunctionId::HandleDebuggerStatement).address(),
            ExternalReference::create_function_id(FunctionId::IsBreakOnException).address(),
            ExternalReference::create_function_id(FunctionId::IterableForEach).address(),
            ExternalReference::create_function_id(FunctionId::ProfileCreateSnapshotDataBlob).address(),
            ExternalReference::create_function_id(FunctionId::ScheduleBreak).address(),
            ExternalReference::create_function_id(FunctionId::ScriptLocationFromLine2).address(),
            ExternalReference::create_function_id(FunctionId::SetGeneratorScopeVariableValue).address(),
            ExternalReference::create_function_id(FunctionId::IncBlockCounter).address(),
            ExternalReference::create_function_id(FunctionId::ForInEnumerate).address(),
            ExternalReference::create_function_id(FunctionId::ForInHasProperty).address(),
            ExternalReference::create_function_id(FunctionId::Call).address(),
            ExternalReference::create_function_id(FunctionId::FunctionGetScriptSource).address(),
            ExternalReference::create_function_id(FunctionId::FunctionGetScriptId).address(),
            ExternalReference::create_function_id(FunctionId::FunctionGetScriptSourcePosition).address(),
            ExternalReference::create_function_id(FunctionId::FunctionGetSourceCode).address(),
            ExternalReference::create_function_id(FunctionId::FunctionIsAPIFunction).address(),
            ExternalReference::create_function_id(FunctionId::AsyncFunctionAwait).address(),
            ExternalReference::create_function_id(FunctionId::AsyncFunctionEnter).address(),
            ExternalReference::create_function_id(FunctionId::AsyncFunctionReject).address(),
            ExternalReference::create_function_id(FunctionId::AsyncFunctionResolve).address(),
            ExternalReference::create_function_id(FunctionId::AsyncGeneratorAwait).address(),
            ExternalReference::create_function_id(FunctionId::AsyncGeneratorReject).address(),
            ExternalReference::create_function_id(FunctionId::AsyncGeneratorResolve).address(),
            ExternalReference::create_function_id(FunctionId::AsyncGeneratorYieldWithAwait).address(),
            ExternalReference::create_function_id(FunctionId::CreateJSGeneratorObject).address(),
            ExternalReference::create_function_id(FunctionId::GeneratorClose).address(),
            ExternalReference::create_function_id(FunctionId::GeneratorGetFunction).address(),
            ExternalReference::create_function_id(FunctionId::GeneratorGetResumeMode).address(),
            ExternalReference::create_function_id(FunctionId::ElementsTransitionAndStoreIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::KeyedLoadIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::KeyedStoreIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::DefineKeyedOwnIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::StoreInArrayLiteralIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::DefineNamedOwnIC_Slow).address(),
            ExternalReference::create_function_id(FunctionId::KeyedStoreIC_Slow).address(),
            ExternalReference::create_function_id(FunctionId::DefineKeyedOwnIC_Slow).address(),
            ExternalReference::create_function_id(FunctionId::LoadElementWithInterceptor).address(),
            ExternalReference::create_function_id(FunctionId::LoadGlobalIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::LoadGlobalIC_Slow).address(),
            ExternalReference::create_function_id(FunctionId::LoadIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::LoadIC_Miss_FromBaseline).address(),
            ExternalReference::create_function_id(FunctionId::PatchLoadICUninitializedBaseline).address(),
            ExternalReference::create_function_id(FunctionId::GetStringLengthAndUpdateFeedback).address(),
            ExternalReference::create_function_id(FunctionId::LoadNoFeedbackIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::LoadWithReceiverIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::LoadWithReceiverNoFeedbackIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::LoadPropertyPastInterceptor).address(),
            ExternalReference::create_function_id(FunctionId::StoreCallbackProperty).address(),
            ExternalReference::create_function_id(FunctionId::StoreGlobalIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::StoreGlobalICNoFeedback_Miss).address(),
            ExternalReference::create_function_id(FunctionId::StoreGlobalIC_Slow).address(),
            ExternalReference::create_function_id(FunctionId::StoreIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::DefineNamedOwnIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::StoreInArrayLiteralIC_Slow).address(),
            ExternalReference::create_function_id(FunctionId::StorePropertyPastInterceptor).address(),
            ExternalReference::create_function_id(FunctionId::CloneObjectIC_Slow).address(),
            ExternalReference::create_function_id(FunctionId::CloneObjectIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::KeyedHasIC_Miss).address(),
            ExternalReference::create_function_id(FunctionId::HasElementWithInterceptor).address(),
            ExternalReference::create_function_id(FunctionId::ObjectAssignTryFastcase).address(),
            ExternalReference::create_function_id(FunctionId::Throw).address(),
            ExternalReference::create_function_id(FunctionId::ThrowTargetNonFunction).address(),
            ExternalReference::create_function_id(FunctionId::ThrowCalledNonCallable).address(),
            ExternalReference::create_function_id(FunctionId::ThrowConstructedNonConstructable).address(),
            ExternalReference::create_function_id(FunctionId::ThrowConstructorReturnedNonObject).address(),
            ExternalReference::create_function_id(FunctionId::ThrowInvalidStringLength).address(),
            ExternalReference::create_function_id(FunctionId::ThrowInvalidTypedArrayAlignment).address(),
            ExternalReference::create_function_id(FunctionId::ThrowIteratorError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowSpreadArgError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowIteratorResultNotAnObject).address(),
            ExternalReference::create_function_id(FunctionId::ThrowNoAccess).address(),
            ExternalReference::create_function_id(FunctionId::ThrowNotConstructor).address(),
            ExternalReference::create_function_id(FunctionId::ThrowPatternAssignmentNonCoercible).address(),
            ExternalReference::create_function_id(FunctionId::ThrowRangeError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowReferenceError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowAccessedUninitializedVariable).address(),
            ExternalReference::create_function_id(FunctionId::VarargStackOverflow).address(),
            ExternalReference::create_function_id(FunctionId::ThrowStackOverflow).address(),
            ExternalReference::create_function_id(FunctionId::ThrowSymbolAsyncIteratorInvalid).address(),
            ExternalReference::create_function_id(FunctionId::ThrowSymbolIteratorInvalid).address(),
            ExternalReference::create_function_id(FunctionId::ThrowThrowMethodMissing).address(),
            ExternalReference::create_function_id(FunctionId::ThrowTypeError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowTypeErrorIfStrict).address(),
            ExternalReference::create_function_id(FunctionId::ReThrow).address(),
            ExternalReference::create_function_id(FunctionId::ReThrowWithMessage).address(),
            ExternalReference::create_function_id(FunctionId::AccessCheck).address(),
            ExternalReference::create_function_id(FunctionId::AllocateByteArray).address(),
            ExternalReference::create_function_id(FunctionId::AllocateInYoungGeneration).address(),
            ExternalReference::create_function_id(FunctionId::AllocateInOldGeneration).address(),
            ExternalReference::create_function_id(FunctionId::AllocateInSharedHeap).address(),
            ExternalReference::create_function_id(FunctionId::AllowDynamicFunction).address(),
            ExternalReference::create_function_id(FunctionId::CreateAsyncFromSyncIterator).address(),
            ExternalReference::create_function_id(FunctionId::CreateListFromArrayLike).address(),
            ExternalReference::create_function_id(FunctionId::DoubleToStringWithRadix).address(),
            ExternalReference::create_function_id(FunctionId::FatalProcessOutOfMemoryInAllocateRaw).address(),
            ExternalReference::create_function_id(FunctionId::FatalProcessOutOfMemoryInvalidArrayLength).address(),
            ExternalReference::create_function_id(FunctionId::FatalInvalidSize).address(),
            ExternalReference::create_function_id(FunctionId::GetAndResetRuntimeCallStats).address(),
            ExternalReference::create_function_id(FunctionId::GetAndResetTurboProfilingData).address(),
            ExternalReference::create_function_id(FunctionId::GetTemplateObject).address(),
            ExternalReference::create_function_id(FunctionId::IncrementUseCounter).address(),
            ExternalReference::create_function_id(FunctionId::InvalidateStringWrapperToPrimitiveProtector).address(),
            ExternalReference::create_function_id(FunctionId::BytecodeBudgetInterrupt_Ignition).address(),
            ExternalReference::create_function_id(FunctionId::BytecodeBudgetInterruptWithStackCheck_Ignition).address(),
            ExternalReference::create_function_id(FunctionId::BytecodeBudgetInterrupt_Sparkplug).address(),
            ExternalReference::create_function_id(FunctionId::BytecodeBudgetInterruptWithStackCheck_Sparkplug)
                .address(),
            ExternalReference::create_function_id(FunctionId::BytecodeBudgetInterrupt_Maglev).address(),
            ExternalReference::create_function_id(FunctionId::BytecodeBudgetLoopInterrupt_Maglev).address(),
            ExternalReference::create_function_id(FunctionId::NotifyContextCellStateWillChange).address(),
            ExternalReference::create_function_id(FunctionId::NewError).address(),
            ExternalReference::create_function_id(FunctionId::NewReferenceError).address(),
            ExternalReference::create_function_id(FunctionId::NewTypeError).address(),
            ExternalReference::create_function_id(FunctionId::OrdinaryHasInstance).address(),
            ExternalReference::create_function_id(FunctionId::PropagateException).address(),
            ExternalReference::create_function_id(FunctionId::ReportMessageFromMicrotask).address(),
            ExternalReference::create_function_id(FunctionId::RunMicrotaskCallback).address(),
            ExternalReference::create_function_id(FunctionId::PerformMicrotaskCheckpoint).address(),
            ExternalReference::create_function_id(FunctionId::StackGuard).address(),
            ExternalReference::create_function_id(FunctionId::HandleNoHeapWritesInterrupts).address(),
            ExternalReference::create_function_id(FunctionId::StackGuardWithGap).address(),
            ExternalReference::create_function_id(FunctionId::TerminateExecution).address(),
            ExternalReference::create_function_id(FunctionId::Typeof).address(),
            ExternalReference::create_function_id(FunctionId::UnwindAndFindExceptionHandler).address(),
            ExternalReference::create_function_id(FunctionId::AddLhsIsStringConstantInternalize).address(),
            ExternalReference::create_function_id(FunctionId::AddRhsIsStringConstantInternalize).address(),
            ExternalReference::create_function_id(FunctionId::FormatList).address(),
            ExternalReference::create_function_id(FunctionId::FormatListToParts).address(),
            ExternalReference::create_function_id(FunctionId::StringToLowerCaseIntl).address(),
            ExternalReference::create_function_id(FunctionId::StringToLocaleLowerCase).address(),
            ExternalReference::create_function_id(FunctionId::StringToUpperCaseIntl).address(),
            ExternalReference::create_function_id(FunctionId::CreateArrayLiteral).address(),
            ExternalReference::create_function_id(FunctionId::CreateObjectLiteral).address(),
            ExternalReference::create_function_id(FunctionId::SetPrototypeProperties).address(),
            ExternalReference::create_function_id(FunctionId::CreateRegExpLiteral).address(),
            ExternalReference::create_function_id(FunctionId::DynamicImportCall).address(),
            ExternalReference::create_function_id(FunctionId::GetImportMetaObject).address(),
            ExternalReference::create_function_id(FunctionId::GetModuleNamespace).address(),
            ExternalReference::create_function_id(FunctionId::GetModuleNamespaceExport).address(),
            ExternalReference::create_function_id(FunctionId::ArrayBufferMaxByteLength).address(),
            ExternalReference::create_function_id(FunctionId::IsSmi).address(),
            ExternalReference::create_function_id(FunctionId::MaxSmi).address(),
            ExternalReference::create_function_id(FunctionId::NumberToStringSlow).address(),
            ExternalReference::create_function_id(FunctionId::Float64ToStringSlow).address(),
            ExternalReference::create_function_id(FunctionId::StringParseFloat).address(),
            ExternalReference::create_function_id(FunctionId::StringParseInt).address(),
            ExternalReference::create_function_id(FunctionId::StringToNumber).address(),
            ExternalReference::create_function_id(FunctionId::AddAsyncDisposableValue).address(),
            ExternalReference::create_function_id(FunctionId::AddDictionaryProperty).address(),
            ExternalReference::create_function_id(FunctionId::AddDisposableValue).address(),
            ExternalReference::create_function_id(FunctionId::AddPrivateBrand).address(),
            ExternalReference::create_function_id(FunctionId::AllocateHeapNumber).address(),
            ExternalReference::create_function_id(FunctionId::CompleteInobjectSlackTrackingForMap).address(),
            ExternalReference::create_function_id(FunctionId::CopyDataProperties).address(),
            ExternalReference::create_function_id(FunctionId::CopyDataPropertiesWithExcludedPropertiesOnStack)
                .address(),
            ExternalReference::create_function_id(FunctionId::CreateDataProperty).address(),
            ExternalReference::create_function_id(FunctionId::CreateIterResultObject).address(),
            ExternalReference::create_function_id(FunctionId::IterableToListWithInterceptor).address(),
            ExternalReference::create_function_id(FunctionId::CheckFastIterableToListPrototype).address(),
            ExternalReference::create_function_id(FunctionId::CreatePrivateAccessors).address(),
            ExternalReference::create_function_id(FunctionId::DefineAccessorPropertyUnchecked).address(),
            ExternalReference::create_function_id(FunctionId::DefineKeyedOwnPropertyInLiteral).address(),
            ExternalReference::create_function_id(FunctionId::DefineGetterPropertyUnchecked).address(),
            ExternalReference::create_function_id(FunctionId::DefineSetterPropertyUnchecked).address(),
            ExternalReference::create_function_id(FunctionId::DeleteProperty).address(),
            ExternalReference::create_function_id(FunctionId::DisposeDisposableStack).address(),
            ExternalReference::create_function_id(FunctionId::GeneratorYieldResult).address(),
            ExternalReference::create_function_id(FunctionId::GetDerivedMap).address(),
            ExternalReference::create_function_id(FunctionId::GetFunctionName).address(),
            ExternalReference::create_function_id(FunctionId::GetOwnPropertyDescriptorObject).address(),
            ExternalReference::create_function_id(FunctionId::GetOwnPropertyKeys).address(),
            ExternalReference::create_function_id(FunctionId::GetPrivateMember).address(),
            ExternalReference::create_function_id(FunctionId::GetProperty).address(),
            ExternalReference::create_function_id(FunctionId::HandleExceptionsInDisposeDisposableStack).address(),
            ExternalReference::create_function_id(FunctionId::HasFastPackedElements).address(),
            ExternalReference::create_function_id(FunctionId::HasInPrototypeChain).address(),
            ExternalReference::create_function_id(FunctionId::HasPrivateMember).address(),
            ExternalReference::create_function_id(FunctionId::HasProperty).address(),
            ExternalReference::create_function_id(FunctionId::InitializeDisposableStack).address(),
            ExternalReference::create_function_id(FunctionId::InternalSetPrototype).address(),
            ExternalReference::create_function_id(FunctionId::IsJSReceiver).address(),
            ExternalReference::create_function_id(FunctionId::JSReceiverPreventExtensionsDontThrow).address(),
            ExternalReference::create_function_id(FunctionId::JSReceiverPreventExtensionsThrow).address(),
            ExternalReference::create_function_id(FunctionId::JSReceiverGetPrototypeOf).address(),
            ExternalReference::create_function_id(FunctionId::JSReceiverSetPrototypeOfDontThrow).address(),
            ExternalReference::create_function_id(FunctionId::JSReceiverSetPrototypeOfThrow).address(),
            ExternalReference::create_function_id(FunctionId::LoadPrivateGetter).address(),
            ExternalReference::create_function_id(FunctionId::LoadPrivateSetter).address(),
            ExternalReference::create_function_id(FunctionId::NewObject).address(),
            ExternalReference::create_function_id(FunctionId::ObjectCreate).address(),
            ExternalReference::create_function_id(FunctionId::ObjectEntries).address(),
            ExternalReference::create_function_id(FunctionId::ObjectEntriesSkipFastPath).address(),
            ExternalReference::create_function_id(FunctionId::ObjectGetOwnPropertyNames).address(),
            ExternalReference::create_function_id(FunctionId::ObjectGetOwnPropertyNamesTryFast).address(),
            ExternalReference::create_function_id(FunctionId::ObjectHasOwnProperty).address(),
            ExternalReference::create_function_id(FunctionId::HasOwnConstDataProperty).address(),
            ExternalReference::create_function_id(FunctionId::ObjectIsExtensible).address(),
            ExternalReference::create_function_id(FunctionId::ObjectKeys).address(),
            ExternalReference::create_function_id(FunctionId::ObjectValues).address(),
            ExternalReference::create_function_id(FunctionId::ObjectValuesSkipFastPath).address(),
            ExternalReference::create_function_id(FunctionId::OptimizeObjectForAddingMultipleProperties).address(),
            ExternalReference::create_function_id(FunctionId::SetDataProperties).address(),
            ExternalReference::create_function_id(FunctionId::SetFunctionName).address(),
            ExternalReference::create_function_id(FunctionId::SetKeyedProperty).address(),
            ExternalReference::create_function_id(FunctionId::DefineObjectOwnProperty).address(),
            ExternalReference::create_function_id(FunctionId::SetNamedProperty).address(),
            ExternalReference::create_function_id(FunctionId::SetOwnPropertyIgnoreAttributes).address(),
            ExternalReference::create_function_id(FunctionId::ShrinkNameDictionary).address(),
            ExternalReference::create_function_id(FunctionId::ShrinkSwissNameDictionary).address(),
            ExternalReference::create_function_id(FunctionId::ToFastProperties).address(),
            ExternalReference::create_function_id(FunctionId::ToLength).address(),
            ExternalReference::create_function_id(FunctionId::ToName).address(),
            ExternalReference::create_function_id(FunctionId::ToNumber).address(),
            ExternalReference::create_function_id(FunctionId::ToNumeric).address(),
            ExternalReference::create_function_id(FunctionId::ToObject).address(),
            ExternalReference::create_function_id(FunctionId::ToString).address(),
            ExternalReference::create_function_id(FunctionId::TryMigrateInstance).address(),
            ExternalReference::create_function_id(FunctionId::TryMigrateInstanceAndMarkMapAsMigrationTarget).address(),
            ExternalReference::create_function_id(FunctionId::SetPrivateMember).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableAdd).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableAllocate).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableDelete).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableDetailsAt).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableElementsCount).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableEquals).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableFindEntry).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableUpdate).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableValueAt).address(),
            ExternalReference::create_function_id(FunctionId::SwissTableKeyAt).address(),
            ExternalReference::create_function_id(FunctionId::Add).address(),
            ExternalReference::create_function_id(FunctionId::Equal).address(),
            ExternalReference::create_function_id(FunctionId::GreaterThan).address(),
            ExternalReference::create_function_id(FunctionId::GreaterThanOrEqual).address(),
            ExternalReference::create_function_id(FunctionId::LessThan).address(),
            ExternalReference::create_function_id(FunctionId::LessThanOrEqual).address(),
            ExternalReference::create_function_id(FunctionId::NotEqual).address(),
            ExternalReference::create_function_id(FunctionId::StrictEqual).address(),
            ExternalReference::create_function_id(FunctionId::StrictNotEqual).address(),
            ExternalReference::create_function_id(FunctionId::ReferenceEqual).address(),
            ExternalReference::create_function_id(FunctionId::EnqueueMicrotask).address(),
            ExternalReference::create_function_id(FunctionId::PromiseHookAfter).address(),
            ExternalReference::create_function_id(FunctionId::PromiseHookBefore).address(),
            ExternalReference::create_function_id(FunctionId::PromiseHookInit).address(),
            ExternalReference::create_function_id(FunctionId::PromiseRejectEventFromStack).address(),
            ExternalReference::create_function_id(FunctionId::PromiseRevokeReject).address(),
            ExternalReference::create_function_id(FunctionId::RejectPromise).address(),
            ExternalReference::create_function_id(FunctionId::ResolvePromise).address(),
            ExternalReference::create_function_id(FunctionId::ConstructSuppressedError).address(),
            ExternalReference::create_function_id(FunctionId::ConstructAggregateErrorHelper).address(),
            ExternalReference::create_function_id(FunctionId::ConstructInternalAggregateErrorHelper).address(),
            ExternalReference::create_function_id(FunctionId::CheckProxyGetSetTrapResult).address(),
            ExternalReference::create_function_id(FunctionId::CheckProxyHasTrapResult).address(),
            ExternalReference::create_function_id(FunctionId::CheckProxyDeleteTrapResult).address(),
            ExternalReference::create_function_id(FunctionId::GetPropertyWithReceiver).address(),
            ExternalReference::create_function_id(FunctionId::IsJSProxy).address(),
            ExternalReference::create_function_id(FunctionId::JSProxyGetHandler).address(),
            ExternalReference::create_function_id(FunctionId::JSProxyGetTarget).address(),
            ExternalReference::create_function_id(FunctionId::SetPropertyWithReceiver).address(),
            ExternalReference::create_function_id(FunctionId::RegExpBuildIndices).address(),
            ExternalReference::create_function_id(FunctionId::RegExpGrowRegExpMatchInfo).address(),
            ExternalReference::create_function_id(FunctionId::RegExpExecMultiple).address(),
            ExternalReference::create_function_id(FunctionId::RegExpInitializeAndCompile).address(),
            ExternalReference::create_function_id(FunctionId::RegExpMatchGlobalAtom).address(),
            ExternalReference::create_function_id(FunctionId::RegExpReplaceRT).address(),
            ExternalReference::create_function_id(FunctionId::RegExpSplit).address(),
            ExternalReference::create_function_id(FunctionId::RegExpStringFromFlags).address(),
            ExternalReference::create_function_id(FunctionId::StringReplaceNonGlobalRegExpWithFunction).address(),
            ExternalReference::create_function_id(FunctionId::StringSplit).address(),
            ExternalReference::create_function_id(FunctionId::RegExpExec).address(),
            ExternalReference::create_function_id(FunctionId::RegExpExperimentalOneshotExec).address(),
            ExternalReference::create_function_id(FunctionId::ThrowConstAssignError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowUsingAssignError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowAwaitUsingAssignError).address(),
            ExternalReference::create_function_id(FunctionId::DeclareEvalFunction).address(),
            ExternalReference::create_function_id(FunctionId::DeclareEvalVar).address(),
            ExternalReference::create_function_id(FunctionId::DeclareGlobals).address(),
            ExternalReference::create_function_id(FunctionId::DeclareModuleExports).address(),
            ExternalReference::create_function_id(FunctionId::DeleteLookupSlot).address(),
            ExternalReference::create_function_id(FunctionId::LoadLookupSlot).address(),
            ExternalReference::create_function_id(FunctionId::LoadLookupSlotInsideTypeof).address(),
            ExternalReference::create_function_id(FunctionId::LoadLookupSlotForCall_Baseline).address(),
            ExternalReference::create_function_id(FunctionId::NewClosure).address(),
            ExternalReference::create_function_id(FunctionId::NewFunctionContext).address(),
            ExternalReference::create_function_id(FunctionId::NewRestParameter).address(),
            ExternalReference::create_function_id(FunctionId::NewSloppyArguments).address(),
            ExternalReference::create_function_id(FunctionId::NewStrictArguments).address(),
            ExternalReference::create_function_id(FunctionId::PushBlockContext).address(),
            ExternalReference::create_function_id(FunctionId::PushCatchContext).address(),
            ExternalReference::create_function_id(FunctionId::PushWithContext).address(),
            ExternalReference::create_function_id(FunctionId::StoreGlobalNoHoleCheckForReplLetOrConst).address(),
            ExternalReference::create_function_id(FunctionId::StoreLookupSlot_Sloppy).address(),
            ExternalReference::create_function_id(FunctionId::StoreLookupSlot_SloppyHoisting).address(),
            ExternalReference::create_function_id(FunctionId::StoreLookupSlot_Strict).address(),
            ExternalReference::create_function_id(FunctionId::ShadowRealmWrappedFunctionCreate).address(),
            ExternalReference::create_function_id(FunctionId::ShadowRealmImportValue).address(),
            ExternalReference::create_function_id(FunctionId::ShadowRealmThrow).address(),
            ExternalReference::create_function_id(FunctionId::FlattenString).address(),
            ExternalReference::create_function_id(FunctionId::GetSubstitution).address(),
            ExternalReference::create_function_id(FunctionId::InternalizeString).address(),
            ExternalReference::create_function_id(FunctionId::StringAdd).address(),
            ExternalReference::create_function_id(FunctionId::StringAdd_LhsIsStringConstant_Internalize).address(),
            ExternalReference::create_function_id(FunctionId::StringAdd_RhsIsStringConstant_Internalize).address(),
            ExternalReference::create_function_id(FunctionId::StringBuilderConcat).address(),
            ExternalReference::create_function_id(FunctionId::StringCharCodeAt).address(),
            ExternalReference::create_function_id(FunctionId::StringCodePointAt).address(),
            ExternalReference::create_function_id(FunctionId::StringCompare).address(),
            ExternalReference::create_function_id(FunctionId::StringEqual).address(),
            ExternalReference::create_function_id(FunctionId::StringEscapeQuotes).address(),
            ExternalReference::create_function_id(FunctionId::StringGreaterThan).address(),
            ExternalReference::create_function_id(FunctionId::StringGreaterThanOrEqual).address(),
            ExternalReference::create_function_id(FunctionId::StringIsWellFormed).address(),
            ExternalReference::create_function_id(FunctionId::StringLastIndexOf).address(),
            ExternalReference::create_function_id(FunctionId::StringLessThan).address(),
            ExternalReference::create_function_id(FunctionId::StringLessThanOrEqual).address(),
            ExternalReference::create_function_id(FunctionId::StringMaxLength).address(),
            ExternalReference::create_function_id(FunctionId::StringReplaceOneCharWithString).address(),
            ExternalReference::create_function_id(FunctionId::StringSubstring).address(),
            ExternalReference::create_function_id(FunctionId::StringToArray).address(),
            ExternalReference::create_function_id(FunctionId::StringToWellFormed).address(),
            ExternalReference::create_function_id(FunctionId::CreatePrivateNameSymbol).address(),
            ExternalReference::create_function_id(FunctionId::CreatePrivateBrandSymbol).address(),
            ExternalReference::create_function_id(FunctionId::CreatePrivateSymbol).address(),
            ExternalReference::create_function_id(FunctionId::SymbolDescriptiveString).address(),
            ExternalReference::create_function_id(FunctionId::SymbolIsPrivate).address(),
            ExternalReference::create_function_id(FunctionId::Abort).address(),
            ExternalReference::create_function_id(FunctionId::AbortCSADcheck).address(),
            ExternalReference::create_function_id(FunctionId::AbortJS).address(),
            ExternalReference::create_function_id(FunctionId::ActiveTierIsIgnition).address(),
            ExternalReference::create_function_id(FunctionId::ActiveTierIsSparkplug).address(),
            ExternalReference::create_function_id(FunctionId::ActiveTierIsMaglev).address(),
            ExternalReference::create_function_id(FunctionId::ActiveTierIsTurbofan).address(),
            ExternalReference::create_function_id(FunctionId::AllocateHeapNumberWithValue).address(),
            ExternalReference::create_function_id(FunctionId::ArrayBufferDetachForceWasm).address(),
            ExternalReference::create_function_id(FunctionId::ArrayIteratorProtector).address(),
            ExternalReference::create_function_id(FunctionId::ArraySpeciesProtector).address(),
            ExternalReference::create_function_id(FunctionId::AssertNotPeeled).address(),
            ExternalReference::create_function_id(FunctionId::AssertPeeled).address(),
            ExternalReference::create_function_id(FunctionId::BaselineOsr).address(),
            ExternalReference::create_function_id(FunctionId::BenchMaglev).address(),
            ExternalReference::create_function_id(FunctionId::BenchTurbofan).address(),
            ExternalReference::create_function_id(FunctionId::BigIntMaxBits).address(),
            ExternalReference::create_function_id(FunctionId::BlockAt).address(),
            ExternalReference::create_function_id(FunctionId::VerifyGetJSBuiltinState).address(),
            ExternalReference::create_function_id(FunctionId::ClearFunctionFeedback).address(),
            ExternalReference::create_function_id(FunctionId::ClearMegamorphicStubCache).address(),
            ExternalReference::create_function_id(FunctionId::CompileBaseline).address(),
            ExternalReference::create_function_id(FunctionId::CompleteInobjectSlackTracking).address(),
            ExternalReference::create_function_id(FunctionId::ConstructConsString).address(),
            ExternalReference::create_function_id(FunctionId::ConstructDouble).address(),
            ExternalReference::create_function_id(FunctionId::ConstructInternalizedString).address(),
            ExternalReference::create_function_id(FunctionId::ConstructSlicedString).address(),
            ExternalReference::create_function_id(FunctionId::ConstructThinString).address(),
            ExternalReference::create_function_id(FunctionId::ConsumeCodeCache).address(),
            ExternalReference::create_function_id(FunctionId::CurrentFrameIsTurbofan).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrint).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrintCppHeapPointerTable).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrintCppHeapPointerTableFilterTag).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrintExternalPointerTable).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrintExternalPointerTableFilterTag).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrintGeneric).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrintFloat).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrintPtr).address(),
            ExternalReference::create_function_id(FunctionId::DebugPrintWord).address(),
            ExternalReference::create_function_id(FunctionId::DebugTrace).address(),
            ExternalReference::create_function_id(FunctionId::DebugTraceMinimal).address(),
            ExternalReference::create_function_id(FunctionId::DeoptimizeFunction).address(),
            ExternalReference::create_function_id(FunctionId::DisableEagerInlining).address(),
            ExternalReference::create_function_id(FunctionId::DisableOptimizationFinalization).address(),
            ExternalReference::create_function_id(FunctionId::DisallowCodegenFromStrings).address(),
            ExternalReference::create_function_id(FunctionId::DisassembleFunction).address(),
            ExternalReference::create_function_id(FunctionId::EnableCodeLoggingForTesting).address(),
            ExternalReference::create_function_id(FunctionId::EnsureFeedbackVectorForFunction).address(),
            ExternalReference::create_function_id(FunctionId::FinalizeOptimization).address(),
            ExternalReference::create_function_id(FunctionId::ForceFlush).address(),
            ExternalReference::create_function_id(FunctionId::MajorGCForCompilerTesting).address(),
            ExternalReference::create_function_id(FunctionId::GetAbstractModuleSource).address(),
            ExternalReference::create_function_id(FunctionId::GetBytecode).address(),
            ExternalReference::create_function_id(FunctionId::ExhaustInterruptBudget).address(),
            ExternalReference::create_function_id(FunctionId::GetCallable).address(),
            ExternalReference::create_function_id(FunctionId::GetCodeCache).address(),
            ExternalReference::create_function_id(FunctionId::GetFeedback).address(),
            ExternalReference::create_function_id(FunctionId::GetFunctionForCurrentFrame).address(),
            ExternalReference::create_function_id(FunctionId::GetInitializerFunction).address(),
            ExternalReference::create_function_id(FunctionId::GetOptimizationStatus).address(),
            ExternalReference::create_function_id(FunctionId::GetUndetectable).address(),
            ExternalReference::create_function_id(FunctionId::GetWeakCollectionSize).address(),
            ExternalReference::create_function_id(FunctionId::GlobalPrint).address(),
            ExternalReference::create_function_id(FunctionId::HasCowElements).address(),
            ExternalReference::create_function_id(FunctionId::HasDictionaryElements).address(),
            ExternalReference::create_function_id(FunctionId::HasDoubleElements).address(),
            ExternalReference::create_function_id(FunctionId::HasElementsInALargeObjectSpace).address(),
            ExternalReference::create_function_id(FunctionId::HasFastElements).address(),
            ExternalReference::create_function_id(FunctionId::HasFastProperties).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedBigInt64Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedBigUint64Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedFloat16Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedFloat32Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedFloat64Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedInt16Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedInt32Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedInt8Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedUint16Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedUint32Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedUint8ClampedElements).address(),
            ExternalReference::create_function_id(FunctionId::HasFixedUint8Elements).address(),
            ExternalReference::create_function_id(FunctionId::HasHoleyElements).address(),
            ExternalReference::create_function_id(FunctionId::HasObjectElements).address(),
            ExternalReference::create_function_id(FunctionId::HasPackedElements).address(),
            ExternalReference::create_function_id(FunctionId::HasSloppyArgumentsElements).address(),
            ExternalReference::create_function_id(FunctionId::HasSmiElements).address(),
            ExternalReference::create_function_id(FunctionId::HasSmiOrObjectElements).address(),
            ExternalReference::create_function_id(FunctionId::HaveSameMap).address(),
            ExternalReference::create_function_id(FunctionId::HeapObjectVerify).address(),
            ExternalReference::create_function_id(FunctionId::ICsAreEnabled).address(),
            ExternalReference::create_function_id(FunctionId::InLargeObjectSpace).address(),
            ExternalReference::create_function_id(FunctionId::InstallBytecode).address(),
            ExternalReference::create_function_id(FunctionId::InYoungGeneration).address(),
            ExternalReference::create_function_id(FunctionId::Is64Bit).address(),
            ExternalReference::create_function_id(FunctionId::IsAtomicsWaitAllowed).address(),
            ExternalReference::create_function_id(FunctionId::IsBeingInterpreted).address(),
            ExternalReference::create_function_id(FunctionId::IsConcatSpreadableProtector).address(),
            ExternalReference::create_function_id(FunctionId::IsConcurrentRecompilationSupported).address(),
            ExternalReference::create_function_id(FunctionId::IsDictPropertyConstTrackingEnabled).address(),
            ExternalReference::create_function_id(FunctionId::IsEfficiencyModeEnabled).address(),
            ExternalReference::create_function_id(FunctionId::IsInPlaceInternalizableString).address(),
            ExternalReference::create_function_id(FunctionId::IsInternalizedString).address(),
            ExternalReference::create_function_id(FunctionId::StringToCString).address(),
            ExternalReference::create_function_id(FunctionId::StringUtf8Value).address(),
            ExternalReference::create_function_id(FunctionId::IsUndefinedDoubleEnabled).address(),
            ExternalReference::create_function_id(FunctionId::IsMaglevEnabled).address(),
            ExternalReference::create_function_id(FunctionId::IsSameHeapObject).address(),
            ExternalReference::create_function_id(FunctionId::IsSharedString).address(),
            ExternalReference::create_function_id(FunctionId::IsInWritableSharedSpace).address(),
            ExternalReference::create_function_id(FunctionId::IsSparkplugEnabled).address(),
            ExternalReference::create_function_id(FunctionId::IsTurbofanEnabled).address(),
            ExternalReference::create_function_id(FunctionId::IsWasmTieringPredictable).address(),
            ExternalReference::create_function_id(FunctionId::MapIteratorProtector).address(),
            ExternalReference::create_function_id(FunctionId::NeverOptimizeFunction).address(),
            ExternalReference::create_function_id(FunctionId::NewRegExpWithBacktrackLimit).address(),
            ExternalReference::create_function_id(FunctionId::NoElementsProtector).address(),
            ExternalReference::create_function_id(FunctionId::NotifyContextDisposed).address(),
            ExternalReference::create_function_id(FunctionId::SetPriorityBestEffort).address(),
            ExternalReference::create_function_id(FunctionId::SetPriorityUserVisible).address(),
            ExternalReference::create_function_id(FunctionId::SetPriorityUserBlocking).address(),
            ExternalReference::create_function_id(FunctionId::OptimizeMaglevOnNextCall).address(),
            ExternalReference::create_function_id(FunctionId::OptimizeFunctionOnNextCall).address(),
            ExternalReference::create_function_id(FunctionId::OptimizeOsr).address(),
            ExternalReference::create_function_id(FunctionId::PrepareFunctionForOptimization).address(),
            ExternalReference::create_function_id(FunctionId::PrintWithNameForAssert).address(),
            ExternalReference::create_function_id(FunctionId::PromiseSpeciesProtector).address(),
            ExternalReference::create_function_id(FunctionId::RegExpSpeciesProtector).address(),
            ExternalReference::create_function_id(FunctionId::RegexpHasBytecode).address(),
            ExternalReference::create_function_id(FunctionId::RegexpHasNativeCode).address(),
            ExternalReference::create_function_id(FunctionId::RegexpIsUnmodified).address(),
            ExternalReference::create_function_id(FunctionId::RegexpQuickCheckRejects).address(),
            ExternalReference::create_function_id(FunctionId::RegexpTypeTag).address(),
            ExternalReference::create_function_id(FunctionId::Resume).address(),
            ExternalReference::create_function_id(FunctionId::RunningInSimulator).address(),
            ExternalReference::create_function_id(FunctionId::RuntimeEvaluateREPL).address(),
            ExternalReference::create_function_id(FunctionId::ScheduleGCInStackCheck).address(),
            ExternalReference::create_function_id(FunctionId::SerializeDeserializeNow).address(),
            ExternalReference::create_function_id(FunctionId::SetAllocationTimeout).address(),
            ExternalReference::create_function_id(FunctionId::SetDispatchTableGCInterval).address(),
            ExternalReference::create_function_id(FunctionId::SetBatterySaverMode).address(),
            ExternalReference::create_function_id(FunctionId::SetForceSlowPath).address(),
            ExternalReference::create_function_id(FunctionId::SetIteratorProtector).address(),
            ExternalReference::create_function_id(FunctionId::SharedGC).address(),
            ExternalReference::create_function_id(FunctionId::ShareObject).address(),
            ExternalReference::create_function_id(FunctionId::SimulateNewspaceFull).address(),
            ExternalReference::create_function_id(FunctionId::StringIsFlat).address(),
            ExternalReference::create_function_id(FunctionId::StringIsOneByteRepresentation).address(),
            ExternalReference::create_function_id(FunctionId::StringIteratorProtector).address(),
            ExternalReference::create_function_id(FunctionId::StringWrapperToPrimitiveProtector).address(),
            ExternalReference::create_function_id(FunctionId::SystemBreak).address(),
            ExternalReference::create_function_id(FunctionId::TakeHeapSnapshot).address(),
            ExternalReference::create_function_id(FunctionId::TraceEnter).address(),
            ExternalReference::create_function_id(FunctionId::TraceExit).address(),
            ExternalReference::create_function_id(FunctionId::TurbofanStaticAssert).address(),
            ExternalReference::create_function_id(FunctionId::AssertEscapeAnalysisElided).address(),
            ExternalReference::create_function_id(FunctionId::TypedArraySpeciesProtector).address(),
            ExternalReference::create_function_id(FunctionId::WaitForBackgroundOptimization).address(),
            ExternalReference::create_function_id(FunctionId::WaitUntilBlocked).address(),
            ExternalReference::create_function_id(FunctionId::DeoptimizeNow).address(),
            ExternalReference::create_function_id(FunctionId::LeakHole).address(),
            ExternalReference::create_function_id(FunctionId::GetHoleNaNLower).address(),
            ExternalReference::create_function_id(FunctionId::GetHoleNaNUpper).address(),
            ExternalReference::create_function_id(FunctionId::GetHoleNaN).address(),
            ExternalReference::create_function_id(FunctionId::GetUndefinedNaN).address(),
            ExternalReference::create_function_id(FunctionId::ArrayBufferDetach).address(),
            ExternalReference::create_function_id(FunctionId::ArrayBufferSetDetachKey).address(),
            ExternalReference::create_function_id(FunctionId::GrowableSharedArrayBufferByteLength).address(),
            ExternalReference::create_function_id(FunctionId::TypedArrayCopyElements).address(),
            ExternalReference::create_function_id(FunctionId::TypedArrayGetBuffer).address(),
            ExternalReference::create_function_id(FunctionId::TypedArraySet).address(),
            ExternalReference::create_function_id(FunctionId::TypedArraySortFast).address(),
            ExternalReference::create_function_id(FunctionId::ThrowWasmJSPISuspendError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowWasmFXSuspendError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowWasmError).address(),
            ExternalReference::create_function_id(FunctionId::ThrowWasmStackOverflow).address(),
            ExternalReference::create_function_id(FunctionId::WasmI32AtomicWait).address(),
            ExternalReference::create_function_id(FunctionId::WasmI64AtomicWait).address(),
            ExternalReference::create_function_id(FunctionId::WasmManagedObjectWait32).address(),
            ExternalReference::create_function_id(FunctionId::WasmManagedObjectWait64).address(),
            ExternalReference::create_function_id(FunctionId::WasmManagedObjectWaitRef).address(),
            ExternalReference::create_function_id(FunctionId::WasmWaitqueueNew).address(),
            ExternalReference::create_function_id(FunctionId::WasmMemoryGrow).address(),
            ExternalReference::create_function_id(FunctionId::WasmStackGuard).address(),
            ExternalReference::create_function_id(FunctionId::WasmStackGuardLoop).address(),
            ExternalReference::create_function_id(FunctionId::WasmThrow).address(),
            ExternalReference::create_function_id(FunctionId::WasmReThrow).address(),
            ExternalReference::create_function_id(FunctionId::WasmThrowJSTypeError).address(),
            ExternalReference::create_function_id(FunctionId::WasmThrowTypeError).address(),
            ExternalReference::create_function_id(FunctionId::WasmThrowRangeError).address(),
            ExternalReference::create_function_id(FunctionId::WasmThrowDataViewTypeError).address(),
            ExternalReference::create_function_id(FunctionId::WasmThrowDataViewDetachedError).address(),
            ExternalReference::create_function_id(FunctionId::WasmRefFunc).address(),
            ExternalReference::create_function_id(FunctionId::WasmInternalFunctionCreateExternal).address(),
            ExternalReference::create_function_id(FunctionId::WasmFunctionTableGet).address(),
            ExternalReference::create_function_id(FunctionId::WasmFunctionTableSet).address(),
            ExternalReference::create_function_id(FunctionId::WasmTableInit).address(),
            ExternalReference::create_function_id(FunctionId::WasmTableCopy).address(),
            ExternalReference::create_function_id(FunctionId::WasmTableGrow).address(),
            ExternalReference::create_function_id(FunctionId::WasmTableFill).address(),
            ExternalReference::create_function_id(FunctionId::WasmJSToWasmObject).address(),
            ExternalReference::create_function_id(FunctionId::WasmWasmToJSObject).address(),
            ExternalReference::create_function_id(FunctionId::WasmExternConvertAny).address(),
            ExternalReference::create_function_id(FunctionId::WasmCompileLazy).address(),
            ExternalReference::create_function_id(FunctionId::WasmAllocateFeedbackVector).address(),
            ExternalReference::create_function_id(FunctionId::WasmLiftoffDeoptFinish).address(),
            ExternalReference::create_function_id(FunctionId::TierUpJSToWasmWrapper).address(),
            ExternalReference::create_function_id(FunctionId::IsWasmExternalFunction).address(),
            ExternalReference::create_function_id(FunctionId::TierUpWasmToJSWrapper).address(),
            ExternalReference::create_function_id(FunctionId::WasmTriggerTierUp).address(),
            ExternalReference::create_function_id(FunctionId::WasmDebugBreak).address(),
            ExternalReference::create_function_id(FunctionId::WasmAllocateDescriptorStruct).address(),
            ExternalReference::create_function_id(FunctionId::WasmArrayCopy).address(),
            ExternalReference::create_function_id(FunctionId::WasmArrayNewSegment).address(),
            ExternalReference::create_function_id(FunctionId::WasmArrayInitSegment).address(),
            ExternalReference::create_function_id(FunctionId::WasmAllocateSuspender).address(),
            ExternalReference::create_function_id(FunctionId::WasmSuspended).address(),
            ExternalReference::create_function_id(FunctionId::WasmAllocateContinuation).address(),
            ExternalReference::create_function_id(FunctionId::ClearWasmSuspenderResumeField).address(),
            ExternalReference::create_function_id(FunctionId::WasmCastToSpecialPrimitiveArray).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringAdd_NoMapCheck_Shared).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringNewSegmentWtf8).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringNewWtf8).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringNewWtf8Array).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringNewWtf16).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringNewWtf16Array).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringConst).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringMeasureUtf8).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringMeasureWtf8).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringEncodeWtf8).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringEncodeWtf16).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringEncodeWtf8Array).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringToUtf8Array).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringAsWtf8).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringViewWtf8Encode).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringViewWtf8Slice).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringFromCodePoint).address(),
            ExternalReference::create_function_id(FunctionId::WasmStringHash).address(),
            ExternalReference::create_function_id(FunctionId::WasmSubstring).address(),
            ExternalReference::create_function_id(FunctionId::WasmSubstringShared).address(),
            ExternalReference::create_function_id(FunctionId::WasmConfigureAllPrototypes).address(),
            ExternalReference::create_function_id(FunctionId::WasmConfigureAllPrototypesOpt).address(),
            ExternalReference::create_function_id(FunctionId::DebugCollectWasmCoverage).address(),
            ExternalReference::create_function_id(FunctionId::WasmTypeAssertionFailed).address(),
            ExternalReference::create_function_id(FunctionId::BuildRefTypeBitfield).address(),
            ExternalReference::create_function_id(FunctionId::CheckIsOnCentralStack).address(),
            ExternalReference::create_function_id(FunctionId::CountUnoptimizedWasmToJSWrapper).address(),
            ExternalReference::create_function_id(FunctionId::DisallowWasmCodegen).address(),
            ExternalReference::create_function_id(FunctionId::EstimateCurrentMemoryConsumption).address(),
            ExternalReference::create_function_id(FunctionId::FlushLiftoffCode).address(),
            ExternalReference::create_function_id(FunctionId::FreezeWasmLazyCompilation).address(),
            ExternalReference::create_function_id(FunctionId::GenerateWasmCompilationHints).address(),
            ExternalReference::create_function_id(FunctionId::GetWasmExceptionTagId).address(),
            ExternalReference::create_function_id(FunctionId::GetWasmExceptionValues).address(),
            ExternalReference::create_function_id(FunctionId::GetWasmRecoveredTrapCount).address(),
            ExternalReference::create_function_id(FunctionId::HasUnoptimizedWasmToJSWrapper).address(),
            ExternalReference::create_function_id(FunctionId::IsLiftoffFunction).address(),
            ExternalReference::create_function_id(FunctionId::IsTurboFanFunction).address(),
            ExternalReference::create_function_id(FunctionId::IsUncompiledWasmFunction).address(),
            ExternalReference::create_function_id(FunctionId::IsWasmCode).address(),
            ExternalReference::create_function_id(FunctionId::IsWasmDebugFunction).address(),
            ExternalReference::create_function_id(FunctionId::IsWasmPartialOOBWriteNoop).address(),
            ExternalReference::create_function_id(FunctionId::IsWasmTrapHandlerEnabled).address(),
            ExternalReference::create_function_id(FunctionId::SetWasmCompileControls).address(),
            ExternalReference::create_function_id(FunctionId::SetWasmInstantiateControls).address(),
            ExternalReference::create_function_id(FunctionId::WasmArray).address(),
            ExternalReference::create_function_id(FunctionId::WasmCompiledExportWrappersCount).address(),
            ExternalReference::create_function_id(FunctionId::WasmDeoptsExecutedCount).address(),
            ExternalReference::create_function_id(FunctionId::WasmDeoptsExecutedForFunction).address(),
            ExternalReference::create_function_id(FunctionId::WasmEnterDebugging).address(),
            ExternalReference::create_function_id(FunctionId::WasmGenerateRandomModule).address(),
            ExternalReference::create_function_id(FunctionId::WasmGetNumberOfInstances).address(),
            ExternalReference::create_function_id(FunctionId::WasmLeaveDebugging).address(),
            ExternalReference::create_function_id(FunctionId::WasmNumCodeSpaces).address(),
            ExternalReference::create_function_id(FunctionId::WasmStruct).address(),
            ExternalReference::create_function_id(FunctionId::WasmSwitchToTheCentralStackCount).address(),
            ExternalReference::create_function_id(FunctionId::WasmTierUpFunction).address(),
            ExternalReference::create_function_id(FunctionId::WasmTraceEnter).address(),
            ExternalReference::create_function_id(FunctionId::WasmTraceExit).address(),
            ExternalReference::create_function_id(FunctionId::WasmTraceMemory).address(),
            ExternalReference::create_function_id(FunctionId::WasmTriggerCodeGC).address(),
            ExternalReference::create_function_id(FunctionId::WasmTraceGlobal).address(),
            ExternalReference::create_function_id(FunctionId::WasmTriggerTierUpForTesting).address(),
            ExternalReference::create_function_id(
                FunctionId::JSFinalizationRegistryRegisterWeakCellWithUnregisterToken,
            )
            .address(),
            ExternalReference::create_function_id(FunctionId::JSWeakRefAddToKeptObjects).address(),
        ];
        for i in 0..Self::NUM_EXTERNAL_REFERENCES {
            *self.tags_ordered_by_address.p().cast::<u32>().offset(i as isize).m() = i;
        }
        let addr_by_tag_less_than = move |a: u32, b: u32| {
            *self.external_reference_by_tag.p().cast::<usize>().offset(a as isize)
                < *self.external_reference_by_tag.p().cast::<usize>().offset(b as isize)
        };
        sort_with_comp_ptr_2(
            begin(self.tags_ordered_by_address.p()),
            end(self.tags_ordered_by_address.p()),
            addr_by_tag_less_than,
        );
    }

    pub const NUM_EXTERNAL_REFERENCES_LIST: u32 = 299;

    pub const NUM_EXTERNAL_REFERENCES_INTRINSICS: u32 = 702;

    pub const NUM_EXTERNAL_REFERENCES: u32 =
        Self::NUM_EXTERNAL_REFERENCES_LIST + Self::NUM_EXTERNAL_REFERENCES_INTRINSICS;
}

/// Translate the signature IDs in the effect handler table from canonical to
/// module-relative or vice-versa.
pub unsafe fn translate_effect_handlers_table(
    ret: Ptr<UniqueArray<u8>>,
    effect_handlers: Vector<u8>,
    translate_sig_id: impl Fn(u32) -> u32 + Copy,
) {
    if effect_handlers.empty() {
        *ret.m() = UniqueArray::new();
        return;
    }
    let mut src = effect_handlers.begin();
    let end = effect_handlers.end();
    rt::scoped!(vector<u8, allocator<u8>>, result = vector::<u8, allocator<u8>>::new());
    result.reserve(effect_handlers.size());
    while src < end {
        let pc_offset = LEBHelper::read_u32v(src.p());
        let tag_and_kind_val = LEBHelper::read_u32v(src.p());
        let tag_index: EffectHandlerTagIndex = {
            let v = rt::room!(EffectHandlerTagIndex);
            *v.tag_and_kind().m() = tag_and_kind_val;
            v
        };
        rt::local!(buf, [u8; MAX_VAR_INT32_SIZE]);
        let mut ptr = buf.cast::<u8>();
        LEBHelper::write_u32v(ptr.p(), pc_offset);
        result.insert_copy_with_last_str(__wrap_iter::from_ptr(result.end_mut()), buf.cast(), ptr);
        ptr = buf.cast();
        LEBHelper::write_u32v(ptr.p(), tag_and_kind_val);
        result.insert_copy_with_last_str(__wrap_iter::from_ptr(result.end_mut()), buf.cast(), ptr);
        if !tag_index.is_switch() {
            let handler_pos = LEBHelper::read_u32v(src.p());
            let old_sig_id = LEBHelper::read_u32v(src.p());
            let new_sig_id: u32 = translate_sig_id(old_sig_id);
            ptr = buf.cast();
            LEBHelper::write_u32v(ptr.p(), handler_pos);
            result.insert_copy_with_last_str(__wrap_iter::from_ptr(result.end_mut()), buf.cast(), ptr);
            ptr = buf.cast();
            LEBHelper::write_u32v(ptr.p(), new_sig_id);
            result.insert_copy_with_last_str(__wrap_iter::from_ptr(result.end_mut()), buf.cast(), ptr);
        }
    }
    UniqueArray::copied_from(ret, span::from_value_vector_ref(result.p()));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleSerializer {
    pub native_module: Ptr<NativeModule>,
    pub code_table: Vector<Ptr<WasmCode>>,
    pub import_statuses: Vector<WellKnownImport>,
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
    pub unsafe fn destroy(&self) {
        self.translated_effect_handlers.destroy();
        self.canonical_sig_ids_to_module_local_ids.destroy_2();
    }
}

impl rt::Destroy for NativeModuleSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeModuleSerializer) { NativeModuleSerializer::destroy(&*this) }
}

impl NativeModuleSerializer {
    pub unsafe fn construct(
        &self,
        module: Ptr<NativeModule>,
        code_table: Vector<Ptr<WasmCode>>,
        import_statuses: Vector<WellKnownImport>,
    ) {
        self.m().native_module = module;
        self.m().code_table = code_table;
        self.m().import_statuses = import_statuses;
        self.m().canonical_sig_ids_to_module_local_ids = UnorderedMapU32U32::new();
        self.m().translated_effect_handlers = UnorderedMapU8::new();
        self.m().write_called = false;
        self.m().total_written_code = 0;
        self.m().num_turbofan_functions = 0;
        rt::dcheck!(!self.native_module.is_null());
        // TODO(mtrofin): persist the export wrappers. Ideally, we'd only persist
        // the unique ones, i.e. the cache.
    }

    pub unsafe fn measure_code(&self, mut code: Ptr<WasmCode>) -> usize {
        if code.is_null() {
            return size_of::<u8>();
        }
        rt::dcheck!(matches!(code.kind(), WasmCodeKind::WasmFunction));
        if !matches!(code.tier(), ExecutionTier::Turbofan) {
            return size_of::<u8>();
        }
        // Coverage-instrumented code contains embedded raw pointers to coverage
        // counter arrays that are not relocatable. Skip serialization so the
        // function gets recompiled on deserialization with fresh coverage data.
        // Return sizeof(uint8_t) to match the single-byte marker (EAGER_FUNCTION)
        // written by write_code.
        if V8_FLAGS.wasm_code_coverage.to_value() {
            return size_of::<u8>();
        }
        rt::object!(
            UniqueArray<u8>,
            effect_handlers = self.translate_effect_handlers_to_module_relative(code.effect_handlers())
        );
        let effect_handlers_size = effect_handlers.size();
        self.translated_effect_handlers.emplace_ref(code.p(), effect_handlers);
        CODE_HEADER_SIZE
            .wrapping_add(code.instructions().size())
            .wrapping_add(code.reloc_info().size())
            .wrapping_add(code.source_positions().size())
            .wrapping_add(code.inlining_positions().size())
            .wrapping_add(code.trapping_instructions_data().size())
            .wrapping_add(code.deopt_data().size())
            .wrapping_add(effect_handlers_size)
    }

    pub unsafe fn measure(&self) -> usize {
        // From {write_header}:
        // From {NativeModuleSerializer::write_header}:
        // total code size
        let mut size = measure_header(self.native_module.compile_imports())
            .wrapping_add(size_of::<usize>())
            .wrapping_add(size_of::<usize>())
            .wrapping_add(self.import_statuses.size() * size_of::<WellKnownImport>());
        // From {write_code}, called repeatedly.
        for code in rt::values(self.code_table.begin(), self.code_table.end()) {
            size = size.wrapping_add(self.measure_code(code));
        }
        // Tiering budget, wrote in {Write} directly.
        size = size.wrapping_add(self.native_module.module().num_declared_functions as usize * size_of::<u32>());
        size
    }

    pub unsafe fn write_header(&self, writer: Ptr<Writer>, total_code_size: usize) {
        // Serialize the set of detected features; this contains
        // - all features detected during module decoding,
        // - all features detected during function body decoding, and
        // - some features detected during compilation; some might still be missing
        //   because installing code and publishing detected features is not atomic.
        writer.write_usize(Ptr::to(&mut self.native_module.compilation_state().detected_features().to_integral()));
        writer.write_usize(total_code_size.p());
        writer.write_vector::<WellKnownImport>(vector_of(self.import_statuses));
    }

    pub unsafe fn write_code(
        &self,
        code: Ptr<WasmCode>,
        writer: Ptr<Writer>,
        function_index_map: Ptr<FlatHashMapU32WasmCodePointer>,
    ) {
        if code.is_null() {
            writer.write_u8(LAZY_FUNCTION_STATIC.p());
            return;
        }
        rt::dcheck!(matches!(code.kind(), WasmCodeKind::WasmFunction));
        // Only serialize TurboFan code, as Liftoff code can contain breakpoints or
        // non-relocatable constants.
        if !matches!(code.tier(), ExecutionTier::Turbofan) {
            // We check if the function has been executed already. If so, we serialize
            // it as {EAGER_FUNCTION} so that upon deserialization the function will
            // get eagerly compiled with Liftoff (if enabled). If the function has not
            // been executed yet, we serialize it as {LAZY_FUNCTION}, and the function
            // will not get compiled upon deserialization.
            let native_module = code.native_module();
            let budget = native_module
                .tiering_budget_array()
                .offset(declared_function_index(native_module.module(), code.index()) as isize)
                .load(MEMORY_ORDER_RELAXED);
            writer.write_u8(
                if budget == initial_tiering_budget(native_module.module().functions.index(code.index() as usize)) {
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
        if V8_FLAGS.wasm_code_coverage.to_value() {
            writer.write_u8(EAGER_FUNCTION_STATIC.p());
            return;
        }
        self.m().num_turbofan_functions = self.num_turbofan_functions.wrapping_add(1);
        writer.write_u8(TURBO_FAN_FUNCTION_STATIC.p());
        // Write the size of the entire code section, followed by the code header.
        writer.write_i32(Ptr::to(&mut code.constant_pool_offset()));
        writer.write_i32(Ptr::to(&mut code.safepoint_table_offset()));
        writer.write_i32(Ptr::to(&mut code.handler_table_offset()));
        writer.write_i32(Ptr::to(&mut code.code_comments_offset()));
        writer.write_i32(Ptr::to(&mut code.jump_table_info_offset()));
        writer.write_i32(Ptr::to(&mut code.unpadded_binary_size()));
        writer.write_i32(Ptr::to(&mut code.stack_slots()));
        writer.write_i32(Ptr::to(&mut code.ool_spills()));
        writer.write_u32(Ptr::to(&mut code.raw_tagged_parameter_slots_for_serialization()));
        writer.write_u32(Ptr::to(&mut (code.instructions().size() as u32)));
        writer.write_u32(Ptr::to(&mut (code.reloc_info().size() as u32)));
        writer.write_u32(Ptr::to(&mut (code.source_positions().size() as u32)));
        writer.write_u32(Ptr::to(&mut (code.inlining_positions().size() as u32)));
        writer.write_u32(Ptr::to(&mut (code.deopt_data().size() as u32)));
        writer.write_u32(Ptr::to(&mut (code.trapping_instructions_data().size() as u32)));
        let it = self.translated_effect_handlers.find_mut_3(code.p());
        // We always call Measure() before serializing the module, so the map should
        // already be filled.
        // DCHECK_NE(it, translated_effect_handlers.end());
        let effect_handlers = Vector::from_span_2(it.second.as_span());
        writer.write_u32(Ptr::to(&mut (effect_handlers.size() as u32)));
        writer.write_wasm_code_kind(Ptr::to(&mut code.kind()));
        writer.write_execution_tier(Ptr::to(&mut code.tier()));
        // Get a pointer to the destination buffer, to hold relocated code.
        let serialized_code_start = writer.current_buffer().begin();
        let code_start = serialized_code_start;
        let code_size = code.instructions().size();
        writer.skip(code_size);
        // Write the reloc info, source positions, inlining positions and protected
        // code.
        writer.write_vector(code.reloc_info());
        writer.write_vector(code.source_positions());
        writer.write_vector(code.inlining_positions());
        writer.write_vector(code.deopt_data());
        writer.write_vector(code.trapping_instructions_data());
        writer.write_vector(effect_handlers);
        rt::memcpy(code_start.cast::<rt::c_void>(), code.instructions().begin().cast::<rt::c_void>(), code_size);
        // Relocate the code.
        let mask: i32 = 16320;
        rt::local!(
            orig_iter = RelocIterator::construct_with_instructions(
                code.instructions(),
                code.reloc_info(),
                code.constant_pool(),
                mask
            )
        );
        rt::object!(mut jit_allocation = WritableJitAllocation::for_non_executable_memory(code_start.raw() as usize, code.instructions().size(), JitAllocationType::WasmCode));
        {
            rt::local!(
                iter = WritableRelocIterator::construct_with_instructions(
                    jit_allocation.p(),
                    Vector::with_data(code_start, code.instructions().size()),
                    code.reloc_info(),
                    (code_start.raw() as usize).wrapping_add(code.constant_pool_offset() as usize),
                    mask
                )
            );
            while !iter.done() {
                let mode = orig_iter.rinfo().rmode();
                match mode {
                    RelocInfoMode::WASM_CALL => {
                        let orig_target = orig_iter.rinfo().wasm_call_address();
                        let tag = self.native_module.get_function_index_from_jump_table_slot(orig_target);
                        set_wasm_callee_tag(iter.rinfo(), tag);
                    }
                    RelocInfoMode::WASM_STUB_CALL => {
                        let target = orig_iter.rinfo().wasm_stub_call_address();
                        let tag = self.native_module.get_builtin_in_jumptable_slot(target) as u32;
                        set_wasm_callee_tag(iter.rinfo(), tag);
                    }
                    RelocInfoMode::WASM_CANONICAL_SIG_ID => {
                        let canonical_sig_id = orig_iter.rinfo().wasm_canonical_sig_id();
                        let module_local_sig_id = self.canonical_sig_id_to_module_local_type_id(canonical_sig_id);
                        iter.rinfo().set_wasm_canonical_sig_id(module_local_sig_id);
                    }
                    RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY => {
                        let target = orig_iter.rinfo().wasm_code_pointer_table_entry();
                        let function_index =
                            *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<WasmCodePointer, u32>>>::at(
                                &*function_index_map,
                                target.p(),
                            );
                        iter.rinfo().set_wasm_code_pointer_table_entry(
                            WasmCodePointer::with_value(function_index),
                            ICacheFlushMode::SKIP_ICACHE_FLUSH,
                        );
                    }
                    RelocInfoMode::WASM_CODE_POINTER => {
                        iter.rinfo().set_wasm_code_pointer(0);
                    }
                    RelocInfoMode::EXTERNAL_REFERENCE => {
                        let orig_target = orig_iter.rinfo().target_external_reference();
                        let ext_ref_tag = ExternalReferenceList::get().tag_from_address(orig_target);
                        set_wasm_callee_tag(iter.rinfo(), ext_ref_tag);
                    }
                    RelocInfoMode::INTERNAL_REFERENCE | RelocInfoMode::INTERNAL_REFERENCE_ENCODED => {
                        let orig_target = orig_iter.rinfo().target_internal_reference();
                        let offset = orig_target.wrapping_sub(code.instruction_start());
                        Assembler::deserialization_set_target_internal_reference_at(
                            iter.rinfo().pc(),
                            offset,
                            jit_allocation.p(),
                        );
                    }
                    _ => {
                        unreachable!();
                    }
                }
                iter.next();
                orig_iter.next();
            }
        }
        // If we copied to an aligned buffer, copy code into serialized buffer.
        if code_start != serialized_code_start {
            rt::memcpy(serialized_code_start.cast::<rt::c_void>(), code_start.cast::<rt::c_void>(), code_size);
        }
        self.m().total_written_code = self.total_written_code.wrapping_add(code_size);
    }

    pub unsafe fn write_tiering_budget(&self, writer: Ptr<Writer>) {
        let mut i: usize = 0;
        while i < self.native_module.module().num_declared_functions as usize {
            writer.write_u32(Ptr::to(&mut self.native_module.tiering_budget_array().add(i).load(MEMORY_ORDER_RELAXED)));
            i += 1;
        }
    }

    pub unsafe fn canonical_sig_id_to_module_local_type_id(&self, canonical_sig_id: u32) -> u32 {
        if self.canonical_sig_ids_to_module_local_ids.empty() {
            let module = self.native_module.module();
            // DCHECK_GE(kMaxUInt32, module->isorecursive_canonical_type_ids.size());
            let num_types = module.types.size();
            // DCHECK_EQ(num_types, module->isorecursive_canonical_type_ids.size());
            let mut local_id: u32 = 0;
            while (local_id as usize) < num_types {
                'next: {
                    // Only add function signatures.
                    if !module.has_signature(ModuleTypeIndex { base: TypeIndex { index: local_id } }) {
                        break 'next;
                    }
                    let canonical_id = module.canonical_sig_id(ModuleTypeIndex { base: TypeIndex { index: local_id } });
                    // Try to emplace, skip if an entry exists already. It does not matter
                    // which local type ID we use if multiple types got canonicalized to the
                    // same ID.
                    self.canonical_sig_ids_to_module_local_ids.emplace_u32(Ptr::to(&mut make_pair::<
                        Ptr<u32>,
                        Ptr<u32>,
                        _,
                        _,
                        u32,
                        u32,
                    >(
                        canonical_id.index,
                        local_id,
                    )));
                }
                local_id = local_id.wrapping_add(1);
            }
        }
        let it = self.canonical_sig_ids_to_module_local_ids.find_mut_2(canonical_sig_id.p());
        // DCHECK_NE(canonical_sig_ids_to_module_local_ids.end(), it);
        it.second
    }

    pub unsafe fn translate_effect_handlers_to_module_relative(
        &self,
        ret: Ptr<UniqueArray<u8>>,
        effect_handlers: Vector<u8>,
    ) {
        translate_effect_handlers_table(ret, effect_handlers, move |sig: u32| {
            self.canonical_sig_id_to_module_local_type_id(sig)
        });
    }

    pub unsafe fn write(&self, writer: Ptr<Writer>) -> bool {
        rt::dcheck!(!self.write_called);
        self.m().write_called = true;
        let mut total_code_size: usize = 0;
        for code in rt::values(self.code_table.begin(), self.code_table.end()) {
            if !code.is_null()
                && matches!(code.tier(), ExecutionTier::Turbofan)
                && !V8_FLAGS.wasm_code_coverage.to_value()
            {
                // DCHECK(is_aligned(code->instructions().size(), CODE_ALIGNMENT));
                total_code_size = total_code_size.wrapping_add(code.instructions().size());
            }
        }
        self.write_header(writer, total_code_size);
        rt::object!(
            FlatHashMapU32WasmCodePointer,
            function_index_map = self.native_module.create_indirect_call_target_to_function_index_map()
        );
        for code in rt::values(self.code_table.begin(), self.code_table.end()) {
            self.write_code(code, writer, function_index_map);
        }
        // No TurboFan-compiled functions in jitless mode.
        if !FlagValues::WASM_JITLESS.to_value() && !V8_FLAGS.wasm_code_coverage.to_value() {
            // If not a single function was written, serialization was not successful.
            if self.num_turbofan_functions == 0 {
                return false;
            }
        }
        // Make sure that the serialized total code size was correct.
        check_eq!(self.total_written_code, total_code_size, c"total_written_code_ == total_code_size");
        self.write_tiering_budget(writer);
        true
    }
}

impl WasmSerializer {
    pub unsafe fn construct(&self, native_module: Ptr<NativeModule>) {
        self.m().native_module = native_module;
        self.code_ref_scope.construct();
        self.m().code_table = vector::<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>::new();
        self.m().import_statuses = vector::<WellKnownImport, allocator<WellKnownImport>>::new();
        rt::object!(PairWasmCodeVector, t = native_module.snapshot_code_table());
        Ptr::to(&mut tie_with_2_args(self.code_table.p(), self.import_statuses.p())).assign_pair(t);
    }

    /// Measure the required buffer size needed for serialization.
    pub unsafe fn get_serialized_native_module_size(&self) -> usize {
        rt::object!(
            serializer = NativeModuleSerializer::construct(
                self.native_module,
                vector_of_vector_2(self.code_table.p()),
                vector_of_vector_2(self.import_statuses.p())
            )
        );
        serializer.measure()
    }

    /// Serialize the {NativeModule} into the provided {buffer}. Returns true on
    /// success and false if the given buffer it too small for serialization.
    pub unsafe fn serialize_native_module(&self, buffer: Vector<u8>) -> bool {
        rt::object!(
            serializer = NativeModuleSerializer::construct(
                self.native_module,
                vector_of_vector_2(self.code_table.p()),
                vector_of_vector_2(self.import_statuses.p())
            )
        );
        let measured_size = serializer.measure();
        if buffer.size() < measured_size {
            return false;
        }
        let mut writer = Writer::new(buffer);
        write_header(writer.p(), self.native_module.enabled_features(), self.native_module.compile_imports());
        if !serializer.write(writer.p()) {
            return false;
        }
        // DCHECK_EQ(measured_size, writer.bytes_written());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializationUnit {
    pub src_code_buffer: Vector<u8>,
    pub code: unique_ptr<WasmCode, default_delete<WasmCode>>,
    pub jump_tables: JumpTablesRef,
}

impl DeserializationUnit {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { src_code_buffer: Vector::new(), code: unique_ptr::new(), jump_tables: JumpTablesRef::new() }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            src_code_buffer: other.src_code_buffer,
            code: unique_ptr::new_move(other.code.p()),
            jump_tables: other.jump_tables,
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().src_code_buffer = other.src_code_buffer;
        self.code.assign_move::<(), (), ()>(other.code.p());
        self.m().jump_tables = other.jump_tables;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.code.destroy::<(), (), (), ()>(); }
}

rt::forward!(DeserializationUnit as NewWithZone<Ptr<DeserializationUnit>, false, (), (), (), false>: new(other: Ptr<DeserializationUnit>) -> Self = Self::new_move);

impl rt::Destroy for DeserializationUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializationUnit) { DeserializationUnit::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializationQueue {
    pub mutex: Mutex,
    pub queue: QueueDeserializationUnit,
}

impl DeserializationQueue {
    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.m().queue = QueueDeserializationUnit::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.queue.destroy::<21, 21>();
        self.mutex.destroy();
    }

    #[inline]
    pub unsafe fn add(&self, batch: Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>) {
        // DCHECK(!batch.empty());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.queue.emplace(batch);
    }

    #[inline]
    pub unsafe fn pop(&self, ret: Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.queue.empty() {
            *ret.m() = vector::new();
            return;
        }
        *ret.m() = vector::new_move(self.queue.front::<21>());
        let _batch = rt::guard(ret);
        self.queue.pop::<21>();
        core::mem::forget(_batch);
    }

    #[inline]
    pub unsafe fn pop_all(&self, ret: Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.queue.empty() {
            *ret.m() = vector::new();
            return;
        }
        *ret.m() = vector::new_move(self.queue.front::<21>());
        let _units = rt::guard(ret);
        self.queue.pop::<21>();
        while !self.queue.empty() {
            ret.insert_copy_with_last_move_iterator(
                __wrap_iter::from_ptr(ret.end_mut()),
                make_move_iterator(self.queue.front::<21>().begin_mut()),
                make_move_iterator(self.queue.front::<21>().end_mut()),
            );
            self.queue.pop::<21>();
        }
        core::mem::forget(_units);
    }

    #[inline]
    pub unsafe fn num_batches(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.queue.size()
    }
}

impl rt::Destroy for DeserializationQueue {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializationQueue) { DeserializationQueue::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleDeserializer {
    pub native_module: Ptr<NativeModule>,
    /// Updated in {read_code}.
    pub remaining_code_size: usize,
    pub current_code_space: Vector<u8>,
    pub current_jump_tables: JumpTablesRef,
    pub lazy_functions: vector<i32, allocator<i32>>,
    pub eager_functions: vector<i32, allocator<i32>>,
}

impl NativeModuleDeserializer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.eager_functions.destroy();
        self.lazy_functions.destroy();
    }

    #[inline]
    pub unsafe fn lazy_functions(&self) -> Vector<i32> { vector_of(self.lazy_functions.p()).to_vector() }

    #[inline]
    pub unsafe fn eager_functions(&self) -> Vector<i32> { vector_of(self.eager_functions.p()).to_vector() }
}

impl rt::Destroy for NativeModuleDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeModuleDeserializer) { NativeModuleDeserializer::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeCodeTask {
    pub base: JobTask,
    pub deserializer: Ptr<NativeModuleDeserializer>,
    pub reloc_queue: Ptr<DeserializationQueue>,
    pub publish_queue: DeserializationQueue,
    pub publishing: AtomicBool,
}

rt::derives!(DeserializeCodeTask, base: JobTask);

impl DeserializeCodeTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DeserializeCodeTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZE_CODE_TASK_VTABLE));
        self.publish_queue.destroy();
        JobTask::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        deserializer: Ptr<NativeModuleDeserializer>,
        reloc_queue: Ptr<DeserializationQueue>,
    ) {
        *self.p().cast::<JobTask>().m() = JobTask::new();
        self.m().vptr = Ptr::new(rt::table!(DESERIALIZE_CODE_TASK_VTABLE));
        self.m().deserializer = deserializer;
        self.m().reloc_queue = reloc_queue;
        self.publish_queue.construct();
        self.m().publishing = AtomicBool::from_value(false);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let mut finished = false;
        while !finished {
            // Repeatedly publish everything that was copied already.
            finished = self.try_publishing(delegate);
            rt::object!(vector<DeserializationUnit, allocator<DeserializationUnit>>, mut batch = self.reloc_queue.pop());
            if batch.empty() {
                break;
            }
            for unit in rt::each(batch.begin_mut().__i, batch.end_mut().__i) {
                self.deserializer.copy_and_relocate(unit);
            }
            self.publish_queue.add(Ptr::to(&mut rt::scoped(vector::new_move(batch.p())).0));
            delegate.notify_concurrency_increase();
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, p1: usize) -> usize {
        // Number of copy&reloc batches, plus 1 if there is also something to
        // publish.
        let publish =
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.publishing, MEMORY_ORDER_RELAXED)
                == false
                && self.publish_queue.num_batches() > 0;
        self.reloc_queue.num_batches().wrapping_add(if publish { 1i32 } else { 0i32 } as usize)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn try_publishing(&self, delegate: Ptr<JobDelegate>) -> bool {
        // Publishing is sequential, so only start publishing if no one else is.
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(&self.publishing, true, MEMORY_ORDER_RELAXED)
        {
            return false;
        }
        rt::object!(code_scope = WasmCodeRefScope::construct());
        loop {
            let mut yield_ = false;
            while !yield_ {
                rt::object!(vector<DeserializationUnit, allocator<DeserializationUnit>>, mut to_publish = self.publish_queue.pop_all());
                if to_publish.empty() {
                    break;
                }
                self.deserializer.publish(Ptr::to(&mut rt::scoped(vector::new_move(to_publish.p())).0));
                yield_ = delegate.should_yield();
            }
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.publishing, false, MEMORY_ORDER_RELAXED);
            if yield_ {
                return true;
            }
            // After finishing publishing, check again if new work arrived in the mean
            // time. If so, continue publishing.
            if self.publish_queue.num_batches() == 0 {
                break;
            }
            if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
                &self.publishing,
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
        type_info: ptr::null(),
        slots: DeserializeCodeTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

impl NativeModuleDeserializer {
    pub unsafe fn construct(&self, native_module: Ptr<NativeModule>) {
        self.m().native_module = native_module;
        self.m().remaining_code_size = 0;
        self.m().current_code_space = Vector::<u8>::new();
        self.m().current_jump_tables = JumpTablesRef::new();
        self.m().lazy_functions = vector::<i32, allocator<i32>>::new();
        self.m().eager_functions = vector::<i32, allocator<i32>>::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn read(&self, reader: Ptr<Reader>) {
        // DCHECK(!read_called);
        self.read_header(reader);
        let total_fns = self.native_module.num_functions();
        let first_wasm_fn = self.native_module.num_imported_functions();
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        rt::object!(reloc_queue = DeserializationQueue::construct());
        // Create a new job without any workers; those are spawned on
        // {notify_concurrency_increase}.
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = V8::get_current_platform().create_job(TaskPriority::UserVisible, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_unique_deserialize_code_task(self.p(), reloc_queue)).0)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_860_VALUE.p() })));
        // Choose a batch size such that we do not create too small batches (>=100k
        // code bytes), but also not too many (<=100 batches).
        let min_batch_size_in_bytes: usize = 100000;
        let batch_limit = min_batch_size_in_bytes.max(self.remaining_code_size / 100);
        rt::scoped!(vector<DeserializationUnit, allocator<DeserializationUnit>>, batch = vector::<DeserializationUnit, allocator<DeserializationUnit>>::new());
        let mut batch_size: usize = 0;
        for i in first_wasm_fn..total_fns {
            rt::scoped!(DeserializationUnit, unit = self.read_code(i as i32, reader));
            if !unit.code.to_bool() {
                continue;
            }
            batch_size = batch_size.wrapping_add(unit.code.instructions().size());
            batch.emplace_back_with_arg_2::<DeserializationUnit, DeserializationUnit>(unit.p());
            if batch_size >= batch_limit {
                (*reloc_queue).add(Ptr::to(&mut rt::scoped(vector::new_move(batch.p())).0));
                // DCHECK(batch.empty());
                batch_size = 0;
                job_handle.notify_concurrency_increase();
            }
        }
        // We should have read the expected amount of code now, and should have fully
        // utilized the allocated code space.
        rt::dcheck!(0 == self.remaining_code_size);
        // DCHECK_EQ(0, current_code_space.size());
        if !batch.empty() {
            (*reloc_queue).add(Ptr::to(&mut rt::scoped(vector::new_move(batch.p())).0));
            job_handle.notify_concurrency_increase();
        }
        // Wait for all tasks to finish, while participating in their work.
        job_handle.join();
        self.read_tiering_budget(reader);
        // Hard fail if there's additional data. We assume that embedders pass valid
        // bytes, as we can only check very few things about it anyway.
        check_eq_2!(0, reader.current_size(), c"0 == reader->current_size()");
    }

    pub unsafe fn read_header(&self, reader: Ptr<Reader>) {
        let detected_features =
            WasmDetectedFeatures::from_wasm_detected_feature(EnumSet::from_integral(reader.read_usize()));
        // Ignore the return value of update_detected_features; all features will be
        // published after deserialization anyway.
        use_2!(Use::new(Ptr::to(
            &mut self.native_module.compilation_state().update_detected_features(detected_features)
        )));
        self.m().remaining_code_size = reader.read_usize();
        let imported = self.native_module.module().num_imported_functions;
        if imported > 0 {
            let well_known_imports = reader.read_vector::<WellKnownImport>(imported as usize);
            self.native_module
                .module()
                .type_feedback
                .well_known_imports
                .initialize_well_known_import(well_known_imports);
        }
    }

    pub unsafe fn read_code(&self, fn_index: i32, reader: Ptr<Reader>) -> DeserializationUnit {
        let code_kind = reader.read_u8();
        if code_kind == LAZY_FUNCTION {
            self.lazy_functions.push_back_copy(fn_index);
            return DeserializationUnit {
                src_code_buffer: Vector::new(),
                code: unique_ptr::new(),
                jump_tables: JumpTablesRef { jump_table_start: NULL_ADDRESS, far_jump_table_start: NULL_ADDRESS },
            };
        }
        if code_kind == EAGER_FUNCTION {
            self.eager_functions.push_back_copy(fn_index);
            return DeserializationUnit {
                src_code_buffer: Vector::new(),
                code: unique_ptr::new(),
                jump_tables: JumpTablesRef { jump_table_start: NULL_ADDRESS, far_jump_table_start: NULL_ADDRESS },
            };
        }
        let constant_pool_offset = reader.read_i32();
        let safepoint_table_offset = reader.read_i32();
        let handler_table_offset = reader.read_i32();
        let code_comment_offset = reader.read_i32();
        let jump_table_info_offset = reader.read_i32();
        let unpadded_binary_size = reader.read_i32();
        let stack_slot_count = reader.read_i32();
        let ool_spill_count = reader.read_i32();
        let tagged_parameter_slots = reader.read_u32();
        let code_size = reader.read_u32();
        let reloc_size = reader.read_u32();
        let source_position_size = reader.read_u32();
        let inlining_position_size = reader.read_u32();
        let deopt_data_size = reader.read_u32();
        // TODO(mliedtke): trapping_instructions_data is the first part of the
        // meta_data array. Ideally the sizes would be in the same order...
        let trapping_instructions_size = reader.read_u32();
        let effect_handlers_size = reader.read_u32();
        let kind = reader.read_wasm_code_kind();
        let tier = reader.read_execution_tier();
        // DCHECK(is_aligned(code_size, CODE_ALIGNMENT));
        rt::dcheck!(self.remaining_code_size >= code_size as usize);
        if self.current_code_space.size() < code_size as usize {
            // Allocate the next code space. Don't allocate more than 90% of
            // {kMaxCodeSpaceSize}, to leave some space for jump tables.
            // Perform the division first to avoid overflow.
            let max_reservation =
                round_up(V8_FLAGS.wasm_max_code_space_size_mb.to_value().wrapping_mul(MB as u32) / 10 * 9) as usize;
            let code_space_size = max_reservation.min(self.remaining_code_size);
            pair { first: self.m().current_code_space, second: self.m().current_jump_tables } =
                self.native_module.allocate_for_deserialized_code(code_space_size);
            // DCHECK_EQ(current_code_space.size(), code_space_size);
            let _cmp = code_size as usize <= self.current_code_space.size();
            rt::check!(_cmp, v8_fatal, c"code_size <= current_code_space_.size()");
            check!(self.current_jump_tables.is_valid(), c"current_jump_tables_.is_valid()");
        }
        let mut unit = DeserializationUnit::new();
        let _unit = rt::guard(unit.p());
        unit.src_code_buffer = reader.read_vector::<u8>(code_size as usize);
        let reloc_info = reader.read_vector::<u8>(reloc_size as usize);
        let source_pos = reader.read_vector::<u8>(source_position_size as usize);
        let inlining_pos = reader.read_vector::<u8>(inlining_position_size as usize);
        let deopt_data = reader.read_vector::<u8>(deopt_data_size as usize);
        let trapping_instructions = reader.read_vector::<u8>(trapping_instructions_size as usize);
        let raw_effect_handlers = reader.read_vector::<u8>(effect_handlers_size as usize);
        rt::object!(
            UniqueArray<u8>,
            effect_handlers = self.translate_effect_handlers_to_canonical(raw_effect_handlers)
        );
        let instructions = self.current_code_space.sub_vector(0, code_size as usize);
        self.current_code_space.add_assign(code_size as usize);
        self.m().remaining_code_size = self.remaining_code_size.wrapping_sub(code_size as usize);
        unit.code.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(self.native_module.add_deserialized_code(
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
                Vector::from_span_2(effect_handlers.as_span()),
            ))
            .0,
        ));
        unit.jump_tables = self.current_jump_tables;
        core::mem::forget(_unit);
        unit
    }

    pub unsafe fn translate_effect_handlers_to_canonical(
        &self,
        ret: Ptr<UniqueArray<u8>>,
        effect_handlers: Vector<u8>,
    ) {
        translate_effect_handlers_table(ret, effect_handlers, move |sig: u32| {
            self.native_module.module().canonical_sig_id(ModuleTypeIndex { base: TypeIndex { index: sig } }).index
        });
    }

    pub unsafe fn copy_and_relocate(&self, unit: Ptr<DeserializationUnit>) {
        rt::object!(
            WritableJitAllocation,
            jit_allocation = ThreadIsolation::register_jit_allocation(
                unit.code.instructions().begin().raw() as usize,
                unit.code.instructions().size(),
                JitAllocationType::WasmCode,
                false
            )
        );
        jit_allocation.copy_code(0, unit.src_code_buffer.begin(), unit.src_code_buffer.size());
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
                    unit.code.instructions(),
                    unit.code.reloc_info(),
                    unit.code.constant_pool(),
                    mask
                )
            );
            while !iter.done() {
                let mode = iter.rinfo().rmode();
                match mode {
                    RelocInfoMode::WASM_CALL => {
                        let tag = get_wasm_callee_tag(iter.rinfo().cast());
                        let target = self.native_module.get_near_call_target_for_function(tag, unit.jump_tables.p());
                        iter.rinfo().set_wasm_call_address(target);
                    }
                    RelocInfoMode::WASM_STUB_CALL => {
                        let tag = get_wasm_callee_tag(iter.rinfo().cast());
                        let target =
                            self.native_module.get_jump_table_entry_for_builtin(tag as Builtin, unit.jump_tables.p());
                        iter.rinfo().set_wasm_stub_call_address(target);
                    }
                    RelocInfoMode::WASM_CANONICAL_SIG_ID => {
                        // This is intentional: in serialized code, we patched embedded
                        // canonical signature IDs with their module-specific equivalents,
                        // so although the accessor is called "wasm_canonical_sig_id()", what
                        // we get back is actually a module-specific signature ID, which we
                        // now need to translate back to a canonical ID.
                        let module_local_sig_id =
                            ModuleTypeIndex { base: TypeIndex { index: iter.rinfo().wasm_canonical_sig_id() } };
                        let canonical_sig_id = self.native_module.module().canonical_sig_id(module_local_sig_id);
                        iter.rinfo().set_wasm_canonical_sig_id(canonical_sig_id.index);
                    }
                    RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY => {
                        let function_index = iter.rinfo().wasm_code_pointer_table_entry().value() as usize;
                        let target =
                            self.native_module.get_code_pointer_handle(checked_cast_u32_usize(function_index) as i32);
                        iter.rinfo().set_wasm_code_pointer_table_entry(target, ICacheFlushMode::SKIP_ICACHE_FLUSH);
                    }
                    RelocInfoMode::WASM_CODE_POINTER => {
                        iter.rinfo().set_wasm_code_pointer(unit.code.get().raw() as usize);
                    }
                    RelocInfoMode::EXTERNAL_REFERENCE => {
                        let tag = get_wasm_callee_tag(iter.rinfo().cast());
                        let address = ExternalReferenceList::get().address_from_tag(tag);
                        iter.rinfo().set_target_external_reference(address, ICacheFlushMode::SKIP_ICACHE_FLUSH);
                    }
                    RelocInfoMode::INTERNAL_REFERENCE | RelocInfoMode::INTERNAL_REFERENCE_ENCODED => {
                        let offset = iter.rinfo().target_internal_reference();
                        let target = unit.code.instruction_start().wrapping_add(offset);
                        Assembler::deserialization_set_target_internal_reference_at(
                            iter.rinfo().pc(),
                            target,
                            jit_allocation,
                        );
                    }
                    _ => {
                        unreachable!();
                    }
                }
                iter.next();
            }
        }
        // Finally, flush the icache for that code.
        flush_instruction_cache_void(unit.code.instructions().begin().cast(), unit.code.instructions().size());
    }

    pub unsafe fn read_tiering_budget(&self, reader: Ptr<Reader>) {
        let size_of_tiering_budget = self.native_module.module().num_declared_functions as usize * size_of::<u32>();
        if size_of_tiering_budget > reader.current_size() {
            return;
        }
        let serialized_budget = reader.read_vector::<u8>(size_of_tiering_budget);
        rt::memcpy(
            self.native_module.tiering_budget_array().cast::<rt::c_void>(),
            serialized_budget.begin().cast::<rt::c_void>(),
            size_of_tiering_budget,
        );
    }

    pub unsafe fn publish(&self, batch: Ptr<vector<DeserializationUnit, allocator<DeserializationUnit>>>) {
        // DCHECK(!batch.empty());
        rt::scoped!(vector<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>, codes = vector::<UnpublishedWasmCode, allocator<UnpublishedWasmCode>>::new());
        codes.reserve_2(batch.size());
        for unit in rt::each(batch.begin_mut().__i, batch.end_mut().__i) {
            // We serialized the code assumptions for well-known imports (see
            // {WasmSerializer::import_statuses}, so when publishing the deserialized
            // code here we do not need to pass any assumptions.
            codes.emplace_back_with_arg_2::<UnpublishedWasmCode, UnpublishedWasmCode>(Ptr::to(
                &mut rt::scoped(UnpublishedWasmCode {
                    code: unique_ptr::new_move(unit.code.p()),
                    assumptions: unique_ptr::with_ptr(*NO_ASSUMPTIONS.p()),
                    for_deopt: false,
                })
                .0,
            ));
        }
        rt::object!(
            vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
            published_codes = self.native_module.publish_code_vector(vector_of(codes.p()))
        );
        for wasm_code in rt::values(published_codes.begin_mut().__i, published_codes.end_mut().__i) {
            wasm_code.maybe_print();
            wasm_code.validate();
        }
    }
}

pub unsafe fn header_matches(
    data: Vector<u8>,
    enabled_features: WasmEnabledFeatures,
    compile_imports: Ptr<CompileTimeImports>,
) -> bool {
    let header_size = measure_header(compile_imports);
    if data.size() < header_size {
        return false;
    }
    rt::object!(SmallVector<u8, 32>, current_header = <SmallVector<u8, 32>>::construct_with_size::<{ INLINE_SIZE_32 }>(header_size, rt::zeroed!(allocator<u8>)));
    let mut writer = Writer::new(vector_of::<_, _, SmallVector<u8, 32>>(current_header));
    write_header(writer.p(), enabled_features, compile_imports);
    // DCHECK_EQ(header_size, writer.bytes_written());
    vector_of::<_, u8, SmallVector<u8, 32>>(current_header).eq_as(data.sub_vector(0, header_size))
}

pub unsafe fn deserialize_native_module(
    isolate: Ptr<Isolate>,
    enabled_features: WasmEnabledFeatures,
    data: Vector<u8>,
    wire_bytes_vec: Ptr<UniqueArray<u8>>,
    compile_imports: Ptr<CompileTimeImports>,
    source_url: string_view,
) -> MaybeDirectHandle<WasmModuleObject> {
    if !is_wasm_codegen_allowed(isolate, DirectHandle::from_handle(isolate.native_context())) {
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
            Vector::from_span(wire_bytes_vec.as_span()),
            false,
            DecodingMethod::Deserialize,
            detected_features.p()
        )
    );
    // The wire bytes were previously considered valid for the same enabled
    // features (checked above).
    check!(!decode_result.failed(), c"!decode_result.failed()");
    rt::scoped!(shared_ptr<WasmModule>, module = shared_ptr::new_move(decode_result.value_move()));
    rt::check!(!eq_value_ptrrtcvoid(module, Ptr::null()), v8_fatal, c"(module) != nullptr");
    let wasm_engine = get_wasm_engine();
    rt::scoped!(
        shared_ptr<NativeModule>,
        shared_native_module = wasm_engine.maybe_get_native_module(
            Vector::from_span(wire_bytes_vec.as_span()),
            enabled_features,
            compile_imports
        )
    );
    if shared_native_module.to_bool() {
        // For consistency, take ownership of the passed `wire_bytes_vec` also when
        // taking a module from cache.
        Ptr::to(&mut rt::scoped(wire_bytes_vec.release_data()).0);
        wasm_engine.use_native_module_in_isolate(shared_native_module.get(), isolate);
    } else {
        let code_size_estimate = WasmCodeManager::estimate_native_module_code_size(module.get());
        shared_native_module.assign_move(Ptr::to(
            &mut rt::scoped(wasm_engine.new_native_module(
                isolate,
                enabled_features,
                detected_features,
                Ptr::to(&mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0),
                shared_ptr::from_shared_ptr_2(module.p()),
                code_size_estimate,
            ))
            .0,
        ));
        // We have to assign a compilation ID here, as it is required for a
        // potential re-compilation, e.g. triggered by
        // {enter_debugging_for_isolate}. The value is -2 so that it is different
        // than the compilation ID of actual compilations, and also different than
        // the sentinel value of the CompilationState.
        shared_native_module.compilation_state().set_compilation_id(-2);
        {
            rt::temp!(t, UniqueArray<u8>);
            shared_native_module.set_wire_bytes({
                t.p().construct(wire_bytes_vec);
                t.live()
            });
        }
        rt::object!(deserializer = NativeModuleDeserializer::construct(shared_native_module.get()));
        let mut reader = Reader::new(data.add(measure_header(compile_imports)));
        deserializer.read(reader.p());
        shared_native_module
            .compilation_state()
            .initialize_after_deserialization(deserializer.lazy_functions(), deserializer.eager_functions());
        // error
        Ptr::to(
            &mut rt::scoped(wasm_engine.update_native_module_cache(
                false,
                shared_ptr::new_copy(shared_native_module),
                isolate,
            ))
            .0,
        );
        // Now publish the full set of detected features (read during
        // deserialization, so potentially more than from decode_wasm_module above).
        detected_features = shared_native_module.compilation_state().detected_features();
        publish_detected_features(detected_features, isolate, true);
    }
    let script = wasm_engine.get_or_create_script(isolate, shared_native_module.p(), source_url);
    let module_object = WasmModuleObject::make(isolate, script, MaybeDirectHandle::new());
    // Finish the Wasm script now and make it public to the debugger.
    isolate.debug().on_after_compile(script);
    // Log the code within the generated module for profiling.
    shared_native_module.log_wasm_codes(isolate, script);
    MaybeDirectHandle::from_direct_handle(module_object)
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_serialization.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
