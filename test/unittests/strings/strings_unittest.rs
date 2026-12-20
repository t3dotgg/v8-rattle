// Copyright 2012 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/strings/strings-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{
    Isolate, Isolate_CreateParams, Isolate_Scope, Isolate_UseCounterFeature, ResourceConstraints,
};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_primitive::{
    Int32, Integer, String__ExternalOneByteStringResource, String__ExternalOneByteStringResource_vtable,
    String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder, String__ExternalStringResourceBase_vtable,
    String__ExternalStringResource_vtable, String__Utf8Value, String__WriteFlags, new_string_type,
};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__math::logarithms::log10_u32_0;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_6111_a6111, __Cr_unique_ptr_73f7_573f7, __Cr_unique_ptr_bf47_bbf47, make_unique_T_712,
    unique_ptr_0856, unique_ptr_12a8, unique_ptr_2c0e, unique_ptr_2c1d, unique_ptr_33b3, unique_ptr_3995,
    unique_ptr_4970, unique_ptr_4ab9, unique_ptr_4b6b, unique_ptr_4d7d, unique_ptr_5043, unique_ptr_518d,
    unique_ptr_51f4, unique_ptr_583c, unique_ptr_5ba6, unique_ptr_65b4, unique_ptr_66bf, unique_ptr_6b00,
    unique_ptr_8ea9, unique_ptr_9668, unique_ptr_Allocator, unique_ptr_ac59, unique_ptr_b72f, unique_ptr_bbf4,
    unique_ptr_bfdf, unique_ptr_cec3, unique_ptr_cf70, unique_ptr_d308, unique_ptr_d5dd, unique_ptr_e0f5,
    unique_ptr_eea4, unique_ptr_f01b, unique_ptr_f203, unique_ptr_f7bf, unique_ptr_f95d, unique_ptr_fabe,
    unique_ptr_feb6,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ScriptOrigin_1};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BitField_u32_2_30, base_kMask_faa4e, base_kShift_e82a8};
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_usize, CmpEQImpl_usize, CmpEQImpl_usize_usize, V8_Fatal,
    base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_74a09,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_c67f9, base_CmpEQImpl_T_T_424_eb435,
    base_CmpEQImpl_T_i32_455_c5fa3, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{OneByteVector_usize, VectorOf_265, base_VectorOf_T_usize_249_128b5, base_Vector_d161b};
use crate::src::common::globals::{allocation_type, kNotFound};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::{CmpEQImpl_i8_i8, CmpGEImpl_i32_i32, CmpGTImpl_i32_u32, CmpNEImpl_u32_i32};
use crate::src::execution::messages::MessageFormatter;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::AlwaysAllocateScopeForTesting;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93,
};
use crate::src::objects::heap_object::{
    HeapObject, IsConsString, IsExternalString_Tagged_HeapObject, IsInternalizedString_Tagged_HeapObject,
    IsSeqOneByteString, IsSeqString_Tagged_HeapObject, IsSeqTwoByteString, IsSlicedString_Tagged_HeapObject,
};
use crate::src::objects::name::{Name, name_hash_field_type};
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, ConsStringIterator, ExternalOneByteString, ExternalString, ExternalTwoByteString, InternalizedString,
    SlicedString, StringCharacterStream, StringShape, String_,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::allocation::{NewArray, StrDup, internal_DeleteArray_T_63_a7703, internal_DeleteArray_T_63_f1433};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_i8_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, GetTypeId_TestWithPlatform,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    AsciiToTwoByteString, AsciiToTwoByteString_u16_ptr, StaticOneByteResource, TryRunJS, WithContextMixin,
    WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

/// Adapted from http://en.wikipedia.org/wiki/Multiply-with-carry
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MyRandomNumberGenerator {
    pub Q: [u32; MyRandomNumberGenerator::kQSize as usize],
    pub c: u32,
    pub i: u32,
}

impl MyRandomNumberGenerator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Self::init(this, 0x5688C73E); }

    #[inline]
    pub unsafe fn init(this: *mut Self, seed: u32) {
        (*this).c = 362436;
        (*this).i = Self::kQSize - 1;
        (*this).Q[0] = seed;
        (*this).Q[1] = seed.wrapping_add(MyRandomNumberGenerator_init_phi);
        (*this).Q[2] =
            seed.wrapping_add(MyRandomNumberGenerator_init_phi).wrapping_add(MyRandomNumberGenerator_init_phi);
        for j in 3..Self::kQSize {
            *(&raw mut (*this).Q as *mut u32).offset(j as isize) = *(&raw mut (*this).Q as *mut u32)
                .offset(j.wrapping_sub(3) as isize)
                ^ *(&raw mut (*this).Q as *mut u32).offset(j.wrapping_sub(2) as isize)
                ^ MyRandomNumberGenerator_init_phi
                ^ j;
        }
    }
}

pub const MyRandomNumberGenerator_init_phi: u32 = 0x9E3779B9;

impl MyRandomNumberGenerator {
    #[inline]
    pub unsafe fn next(this: *mut Self) -> u32 {
        let a: usize = 18782;
        let r: u32 = 0xFFFFFFFE;
        (*this).i = (*this).i.wrapping_add(1) & (Self::kQSize - 1);
        let t = a
            .wrapping_mul(*(&raw mut (*this).Q as *mut u32).offset((*this).i as isize) as usize)
            .wrapping_add((*this).c as usize);
        (*this).c = (t >> 32) as u32;
        let mut x = (t as u32).wrapping_add((*this).c);
        if x < (*this).c {
            x = x.wrapping_add(1);
            (*this).c = (*this).c.wrapping_add(1);
        }
        let p_1 = (&raw mut (*this).Q as *mut u32).offset((*this).i as isize);
        *p_1 = r.wrapping_sub(x);
        *p_1
    }

    #[inline]
    pub unsafe fn next_i32(this: *mut Self, max: i32) -> u32 { rt::rem(Self::next(this), max as u32) }

    #[inline]
    pub unsafe fn next_f64(this: *mut Self, threshold: f64) -> bool {
        rt::check!(threshold >= 0.0 && threshold <= 1.0, V8_Fatal, c"threshold >= 0.0 && threshold <= 1.0");
        if threshold == 1.0 {
            return true;
        }
        if threshold == 0.0 {
            return false;
        }
        let value = Self::next(this) % 100000;
        threshold > value as f64 / 100000.0
    }

    pub const kQSize: u32 = 4096;
}

pub const DEEP_DEPTH: i32 = 8 * 1024;

pub const SUPER_DEEP_DEPTH: i32 = 80 * 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Resource {
    pub base: String__ExternalStringResource,
    pub data_: *const u16,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Resource_vtable {
    pub destroy: unsafe fn(*mut Resource),
    pub delete: unsafe fn(*mut Resource),
    pub IsCacheable: unsafe fn(*const Resource) -> bool,
    pub Unaccount: unsafe fn(*mut Resource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const Resource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const Resource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut Resource),
    pub Lock: unsafe fn(*const Resource),
    pub Unlock: unsafe fn(*const Resource),
    pub data: unsafe fn(*const Resource) -> *const u16,
    pub length: unsafe fn(*const Resource) -> usize,
}

pub static Resource_VTABLE: rt::Const<(rt::VTable<Resource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Resource_vtable {
        destroy: Resource::dtor,
        delete: |p0| unsafe {
            Resource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: |p0| unsafe {
            String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
        },
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: Resource::data,
        length: Resource::length,
    },
},));

impl Resource {
    #[inline]
    pub unsafe fn new(data: *const u16, length: usize) -> Self {
        let mut this = Self { base: String__ExternalStringResource::new(), data_: data, length_: length };
        this.base.base.vptr = &raw const Resource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Resource_VTABLE.0.0.slots as *const rt::Table;
        internal_DeleteArray_T_63_a7703::<u16>((*this).data_);
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: *const i8,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource_vtable {
    pub destroy: unsafe fn(*mut OneByteResource),
    pub delete: unsafe fn(*mut OneByteResource),
    pub IsCacheable: unsafe fn(*const OneByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut OneByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const OneByteResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const OneByteResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut OneByteResource),
    pub Lock: unsafe fn(*const OneByteResource),
    pub Unlock: unsafe fn(*const OneByteResource),
    pub data: unsafe fn(*const OneByteResource) -> *const i8,
    pub length: unsafe fn(*const OneByteResource) -> usize,
}

pub static OneByteResource_VTABLE: rt::Const<(rt::VTable<OneByteResource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OneByteResource_vtable {
        destroy: OneByteResource::dtor,
        delete: |p0| unsafe {
            OneByteResource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: |p0| unsafe {
            String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
        },
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: OneByteResource::data,
        length: OneByteResource::length,
    },
},));

impl OneByteResource {
    #[inline]
    pub unsafe fn new(data: *const i8, length: usize) -> Self {
        let mut this = Self { base: String__ExternalOneByteStringResource::new(), data_: data, length_: length };
        this.base.base.vptr = &raw const OneByteResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const OneByteResource_VTABLE.0.0.slots as *const rt::Table;
        internal_DeleteArray_T_63_a7703::<i8>((*this).data_);
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}

pub unsafe fn InitializeBuildingBlocks(
    isolate: *mut crate::src::execution::isolate::Isolate,
    building_blocks: *mut Handle<String_>,
    bb_length: i32,
    long_blocks: bool,
    rng: *mut MyRandomNumberGenerator,
) {
    // A list of pointers that we don't have any interest in cleaning up.
    // If they are reachable from a root then leak detection won't complain.
    let factory = crate::src::execution::isolate::Isolate::factory(isolate);
    let v8_isolate = isolate as *mut Isolate;
    for i in 0..bb_length {
        let mut len = MyRandomNumberGenerator::next_i32(rng, 16);
        let mut slice_head_chars: u32 = 0;
        let mut slice_tail_chars: u32 = 0;
        let mut slice_depth: u32 = 0;
        for _ in 0..3i32 {
            if MyRandomNumberGenerator::next_f64(rng, 0.35) {
                slice_depth = slice_depth.wrapping_add(1);
            }
        }
        // Must truncate something for a slice string. Loop until
        // at least one end will be sliced.
        while slice_head_chars == 0 && slice_tail_chars == 0 {
            slice_head_chars = MyRandomNumberGenerator::next_i32(rng, 15);
            slice_tail_chars = MyRandomNumberGenerator::next_i32(rng, 12);
        }
        if long_blocks {
            // Generate building blocks which will never be merged
            len = len.wrapping_add(ConsString::kMinLength + 1);
        } else if len > 14 {
            len = len.wrapping_add(1234);
        }
        // Don't slice 0 length strings.
        if len == 0 {
            slice_depth = 0;
        }
        let slice_length = slice_depth.wrapping_mul(slice_head_chars.wrapping_add(slice_tail_chars));
        len = len.wrapping_add(slice_length);
        match MyRandomNumberGenerator::next_i32(rng, 4) {
            0 => {
                rt::local!(buf, [u16; 2000]);
                for j in 0..len {
                    *(buf as *mut u16).offset(j as isize) = MyRandomNumberGenerator::next_i32(rng, 0x10000) as u16;
                }
                *building_blocks.offset(i as isize) = Factory::NewStringFromTwoByte(
                    factory,
                    base_Vector_d161b::<u16>::new_T_usize(buf as *const u16, len as usize),
                    allocation_type::kYoung,
                )
                .ToHandleChecked();
                for j in 0..len {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        *(buf as *mut u16).offset(j as isize),
                        String_::Get(
                            (*building_blocks.offset(i as isize)).internal_op_arrow_const_e867b().op_arrow(),
                            j,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            1 => {
                rt::local!(buf, [i8; 2000]);
                for j in 0..len {
                    *(buf as *mut i8).offset(j as isize) = MyRandomNumberGenerator::next_i32(rng, 0x80) as i8;
                }
                *building_blocks.offset(i as isize) =
                    FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
                        factory as *mut FactoryBase<Factory>,
                        OneByteVector_usize(buf as *const i8, len as usize),
                        allocation_type::kYoung,
                    )
                    .ToHandleChecked();
                for j in 0..len {
                    let _cmp = CmpEQImpl_i8_u16(
                        *(buf as *mut i8).offset(j as isize),
                        String_::Get(
                            (*building_blocks.offset(i as isize)).internal_op_arrow_const_e867b().op_arrow(),
                            j,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            2 => {
                let buf = NewArray::<u16>(len as usize);
                for j in 0..len {
                    *buf.offset(j as isize) = MyRandomNumberGenerator::next_i32(rng, 0x10000) as u16;
                }
                let resource = rt::new_at(
                    rt::operator_new(size_of::<Resource>()) as *mut Resource,
                    Resource::new(buf, len as usize),
                );
                *building_blocks.offset(i as isize) = Utils::OpenHandle_String__ptr(
                    Local::<crate::include::v8_primitive::String_>::op_deref(&MaybeLocal::<
                        crate::include::v8_primitive::String_,
                    >::ToLocalChecked(
                        &mut crate::include::v8_primitive::String_::NewExternalTwoByte(
                            v8_isolate,
                            resource as *mut String__ExternalStringResource,
                        ),
                    )),
                    false,
                );
                for j in 0..len {
                    let _cmp = base_CmpEQImpl_T_T_424_eb435(
                        *buf.offset(j as isize),
                        String_::Get(
                            (*building_blocks.offset(i as isize)).internal_op_arrow_const_e867b().op_arrow(),
                            j,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            3 => {
                let buf = NewArray::<i8>(len as usize);
                for j in 0..len {
                    *buf.offset(j as isize) = MyRandomNumberGenerator::next_i32(rng, 0x80) as i8;
                }
                let resource = rt::new_at(
                    rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
                    OneByteResource::new(buf, len as usize),
                );
                *building_blocks.offset(i as isize) = Utils::OpenHandle_String__ptr(
                    Local::<crate::include::v8_primitive::String_>::op_deref(&MaybeLocal::<
                        crate::include::v8_primitive::String_,
                    >::ToLocalChecked(
                        &mut crate::include::v8_primitive::String_::NewExternalOneByte(
                            v8_isolate,
                            resource as *mut String__ExternalOneByteStringResource,
                        ),
                    )),
                    false,
                );
                for j in 0..len {
                    let _cmp = CmpEQImpl_i8_u16(
                        *buf.offset(j as isize),
                        String_::Get(
                            (*building_blocks.offset(i as isize)).internal_op_arrow_const_e867b().op_arrow(),
                            j,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            _ => {}
        }
        let mut j = slice_depth as i32;
        while j > 0 {
            *building_blocks.offset(i as isize) = Factory::NewSubString_String__Handle(
                factory,
                *building_blocks.offset(i as isize),
                slice_head_chars,
                String_::length((*building_blocks.offset(i as isize)).internal_op_arrow_const_e867b().op_arrow())
                    .wrapping_sub(slice_tail_chars),
            );
            j = j.wrapping_sub(1);
        }
        rt::check!(
            len == String_::length((*building_blocks.offset(i as isize)).internal_op_arrow_const_e867b().op_arrow())
                .wrapping_add(slice_length),
            V8_Fatal,
            c"len == building_blocks[i]->length() + slice_length"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsStringStats {
    pub leaves_: i32,
    pub empty_leaves_: i32,
    pub chars_: i32,
    pub left_traversals_: i32,
    pub right_traversals_: i32,
}

impl ConsStringStats {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Self::Reset(this); }

    pub unsafe fn Reset(this: *mut Self) {
        (*this).leaves_ = 0;
        (*this).empty_leaves_ = 0;
        (*this).chars_ = 0;
        (*this).left_traversals_ = 0;
        (*this).right_traversals_ = 0;
    }

    pub unsafe fn VerifyEqual(this: *const Self, that: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).leaves_, (*that).leaves_);
        rt::check!(_cmp, V8_Fatal, c"this->leaves_ == that.leaves_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).empty_leaves_, (*that).empty_leaves_);
        rt::check!(_cmp, V8_Fatal, c"this->empty_leaves_ == that.empty_leaves_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).chars_, (*that).chars_);
        rt::check!(_cmp, V8_Fatal, c"this->chars_ == that.chars_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).left_traversals_, (*that).left_traversals_);
        rt::check!(_cmp, V8_Fatal, c"this->left_traversals_ == that.left_traversals_");
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).right_traversals_, (*that).right_traversals_);
        rt::check!(_cmp, V8_Fatal, c"this->right_traversals_ == that.right_traversals_");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsStringGenerationData {
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    /// Input variables.
    pub early_termination_threshold_: f64,
    pub leftness_: f64,
    pub rightness_: f64,
    pub empty_leaf_threshold_: f64,
    pub max_leaves_: i32,
    /// Cached data.
    pub building_blocks_: [Handle<String_>; ConsStringGenerationData::kNumberOfBuildingBlocks as usize],
    pub empty_string_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    pub rng_: MyRandomNumberGenerator,
    /// Stats.
    pub stats_: ConsStringStats,
    pub early_terminations_: i32,
}

impl ConsStringGenerationData {
    pub const kNumberOfBuildingBlocks: i32 = 256;

    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate, long_blocks: bool) {
        (*this).isolate_ = isolate;
        rt::construct_array(
            &raw mut (*this).building_blocks_ as *mut Handle<String_>,
            rt::len(&raw const (*this).building_blocks_),
            |e_1| *e_1 = Handle::<String_>::new(),
        );
        (*this).empty_string_ = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
        MyRandomNumberGenerator::ctor(&raw mut (*this).rng_);
        ConsStringStats::ctor(&raw mut (*this).stats_);
        MyRandomNumberGenerator::init(&raw mut (*this).rng_, 0x5688C73E);
        InitializeBuildingBlocks(
            (*this).isolate_,
            &raw mut (*this).building_blocks_ as *mut Handle<String_>,
            Self::kNumberOfBuildingBlocks,
            long_blocks,
            &raw mut (*this).rng_,
        );
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_op_assign_T_758_6858d::<InternalizedString>(
            &raw mut (*this).empty_string_,
            ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_string(),
        );
        Self::Reset(this);
    }

    #[inline]
    pub unsafe fn block_u32(this: *mut Self, offset: u32) -> Handle<String_> {
        *(&raw mut (*this).building_blocks_ as *mut Handle<String_>)
            .offset((offset % Self::kNumberOfBuildingBlocks as u32) as isize)
    }

    #[inline]
    pub unsafe fn block(this: *mut Self, offset: i32) -> Handle<String_> {
        let _cmp = CmpGEImpl_i32_i32(offset, 0);
        rt::check!(_cmp, V8_Fatal, c"offset >= 0");
        *(&raw mut (*this).building_blocks_ as *mut Handle<String_>)
            .offset((offset % Self::kNumberOfBuildingBlocks) as isize)
    }

    pub unsafe fn Reset(this: *mut Self) {
        (*this).early_termination_threshold_ = 0.01;
        (*this).leftness_ = 0.75;
        (*this).rightness_ = 0.75;
        (*this).empty_leaf_threshold_ = 0.02;
        (*this).max_leaves_ = 1000;
        ConsStringStats::Reset(&raw mut (*this).stats_);
        (*this).early_terminations_ = 0;
        MyRandomNumberGenerator::init(&raw mut (*this).rng_, 0x5688C73E);
    }
}

pub unsafe fn AccumulateStats(
    cons_string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    stats: *mut ConsStringStats,
) {
    let left_length = String_::length(ConsString::first(cons_string.op_arrow()).op_arrow());
    let right_length = String_::length(ConsString::second(cons_string.op_arrow()).op_arrow());
    rt::check!(
        String_::length(cons_string.op_arrow() as *const String_) == left_length.wrapping_add(right_length),
        V8_Fatal,
        c"cons_string->length() == left_length + right_length"
    );
    // Check left side.
    let left_is_cons = IsConsString(ConsString::first(cons_string.op_arrow()).base);
    if left_is_cons {
        (*stats).left_traversals_ = (*stats).left_traversals_.wrapping_add(1);
        AccumulateStats(
            internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                ConsString::first(cons_string.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            stats,
        );
    } else {
        let _cmp = CmpNEImpl_u32_i32(left_length, 0);
        rt::check!(_cmp, V8_Fatal, c"left_length != 0");
        (*stats).leaves_ = (*stats).leaves_.wrapping_add(1);
        (*stats).chars_ = (*stats).chars_.wrapping_add(left_length as i32);
    }
    // Check right side.
    if IsConsString(ConsString::second(cons_string.op_arrow()).base) {
        (*stats).right_traversals_ = (*stats).right_traversals_.wrapping_add(1);
        AccumulateStats(
            internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                ConsString::second(cons_string.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            stats,
        );
    } else {
        if right_length == 0 {
            (*stats).empty_leaves_ = (*stats).empty_leaves_.wrapping_add(1);
            rt::check!(!left_is_cons, V8_Fatal, c"!left_is_cons");
        }
        (*stats).leaves_ = (*stats).leaves_.wrapping_add(1);
        (*stats).chars_ = (*stats).chars_.wrapping_add(right_length as i32);
    }
}

pub unsafe fn AccumulateStats_DirectHandle_String_(cons_string: DirectHandle<String_>, stats: *mut ConsStringStats) {
    if IsConsString(cons_string.internal_op_deref_const_6bcd5().base) {
        AccumulateStats(
            internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                cons_string.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
            stats,
        );
        return;
    }
    // This string got flattened by gc.
    (*stats).chars_ = (*stats)
        .chars_
        .wrapping_add(String_::length(cons_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32);
}

pub unsafe fn AccumulateStatsWithOperator(
    cons_string: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    stats: *mut ConsStringStats,
) {
    rt::local!(iter, ConsStringIterator);
    ConsStringIterator::ctor_Tagged_ConsString(iter, cons_string, 0);
    let mut offset: u32 = 0;
    let mut string = ConsStringIterator::Next(iter, &raw mut offset);
    while !string.base.is_null() {
        // Accumulate stats.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(0, offset);
        rt::check!(_cmp, V8_Fatal, c"0 == offset");
        (*stats).leaves_ = (*stats).leaves_.wrapping_add(1);
        (*stats).chars_ = (*stats).chars_.wrapping_add(String_::length(string.op_arrow()) as i32);
        string = ConsStringIterator::Next(iter, &raw mut offset);
    }
}

pub unsafe fn VerifyConsString(root: DirectHandle<String_>, data: *mut ConsStringGenerationData) {
    // Verify basic data.
    rt::check!(IsConsString(root.internal_op_deref_const_6bcd5().base), V8_Fatal, c"IsConsString(*root)");
    let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
        String_::length(root.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        (*data).stats_.chars_,
    );
    rt::check!(_cmp, V8_Fatal, c"root->length() == data->stats_.chars_");
    // Recursive verify.
    rt::local!(stats, ConsStringStats);
    ConsStringStats::ctor(stats);
    AccumulateStats(
        internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
            root.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        ),
        stats,
    );
    ConsStringStats::VerifyEqual(stats, &raw const (*data).stats_);
    // Iteratively verify.
    ConsStringStats::Reset(stats);
    AccumulateStatsWithOperator(
        internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
            root.internal_op_deref_const_6bcd5(),
            SourceLocation::CurrentIfDebug(),
        ),
        stats,
    );
    // Don't see these. Must copy over.
    (*stats).empty_leaves_ = (*data).stats_.empty_leaves_;
    (*stats).left_traversals_ = (*data).stats_.left_traversals_;
    (*stats).right_traversals_ = (*data).stats_.right_traversals_;
    // Adjust total leaves to compensate.
    (*stats).leaves_ = (*stats).leaves_.wrapping_add((*stats).empty_leaves_);
    ConsStringStats::VerifyEqual(stats, &raw const (*data).stats_);
}

pub unsafe fn ConstructRandomString(data: *mut ConsStringGenerationData, max_recursion: u32) -> Handle<String_> {
    let isolate = (*data).isolate_;
    let factory = crate::src::execution::isolate::Isolate::factory(isolate);
    // Compute termination characteristics.
    let mut terminate = false;
    let flat = MyRandomNumberGenerator::next_f64(&raw mut (*data).rng_, (*data).empty_leaf_threshold_);
    let terminate_early =
        MyRandomNumberGenerator::next_f64(&raw mut (*data).rng_, (*data).early_termination_threshold_);
    if terminate_early {
        (*data).early_terminations_ = (*data).early_terminations_.wrapping_add(1);
    }
    // The obvious condition.
    terminate |= max_recursion == 0;
    // Flat cons string terminate by definition.
    terminate |= flat;
    // Cap for max leaves.
    terminate |= (*data).stats_.leaves_ >= (*data).max_leaves_;
    // Roll the dice.
    terminate |= terminate_early;
    // Compute termination characteristics for each side.
    let terminate_left = terminate || !MyRandomNumberGenerator::next_f64(&raw mut (*data).rng_, (*data).leftness_);
    let terminate_right = terminate || !MyRandomNumberGenerator::next_f64(&raw mut (*data).rng_, (*data).rightness_);
    // Generate left string.
    let mut left = Handle::<String_>::new();
    if terminate_left {
        left = ConsStringGenerationData::block_u32(data, MyRandomNumberGenerator::next(&raw mut (*data).rng_));
        (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(1);
        (*data).stats_.chars_ =
            (*data).stats_.chars_.wrapping_add(String_::length(left.internal_op_arrow_const_e867b().op_arrow()) as i32);
    } else {
        (*data).stats_.left_traversals_ = (*data).stats_.left_traversals_.wrapping_add(1);
    }
    // Generate right string.
    let mut right = Handle::<String_>::new();
    if terminate_right {
        right = ConsStringGenerationData::block_u32(data, MyRandomNumberGenerator::next(&raw mut (*data).rng_));
        (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(1);
        (*data).stats_.chars_ = (*data)
            .stats_
            .chars_
            .wrapping_add(String_::length(right.internal_op_arrow_const_e867b().op_arrow()) as i32);
    } else {
        (*data).stats_.right_traversals_ = (*data).stats_.right_traversals_.wrapping_add(1);
    }
    // Generate the necessary sub-nodes recursively.
    if !terminate_right {
        // Need to balance generation fairly.
        if !terminate_left && MyRandomNumberGenerator::next_f64(&raw mut (*data).rng_, 0.5) {
            left = ConstructRandomString(data, max_recursion.wrapping_sub(1));
        }
        right = ConstructRandomString(data, max_recursion.wrapping_sub(1));
    }
    if !terminate_left && left.base.is_null() {
        left = ConstructRandomString(data, max_recursion.wrapping_sub(1));
    }
    // Build the cons string.
    let root =
        FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(
            factory as *mut FactoryBase<Factory>,
            left,
            right,
            allocation_type::kYoung,
        )
        .ToHandleChecked();
    rt::check!(
        IsConsString(root.internal_op_deref_const_a21ff().base)
            && !String_::IsFlat(root.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"IsConsString(*root) && !root->IsFlat()"
    );
    // Special work needed for flat string.
    if flat {
        (*data).stats_.empty_leaves_ = (*data).stats_.empty_leaves_.wrapping_add(1);
        String_::Flatten_String__Handle(isolate, root, allocation_type::kYoung);
        rt::check!(
            IsConsString(root.internal_op_deref_const_a21ff().base)
                && String_::IsFlat(root.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"IsConsString(*root) && root->IsFlat()"
        );
    }
    root
}

pub unsafe fn ConstructLeft(data: *mut ConsStringGenerationData, depth: i32) -> Handle<String_> {
    let factory = crate::src::execution::isolate::Isolate::factory((*data).isolate_);
    let mut answer =
        Factory::NewStringFromStaticChars::<1>(factory, rt::EMPTY.as_ptr() as *const [i8; 1], allocation_type::kYoung);
    (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(1);
    for i in 0..depth {
        let block = ConsStringGenerationData::block(data, i);
        let next = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, answer, block, allocation_type::kYoung).ToHandleChecked();
        if IsConsString(next.internal_op_deref_const_a21ff().base) {
            (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(1);
        }
        (*data).stats_.chars_ = (*data)
            .stats_
            .chars_
            .wrapping_add(String_::length(block.internal_op_arrow_const_e867b().op_arrow()) as i32);
        answer = next;
    }
    (*data).stats_.left_traversals_ = (*data).stats_.leaves_.wrapping_sub(2);
    answer
}

pub unsafe fn ConstructRight(data: *mut ConsStringGenerationData, depth: i32) -> Handle<String_> {
    let factory = crate::src::execution::isolate::Isolate::factory((*data).isolate_);
    let mut answer =
        Factory::NewStringFromStaticChars::<1>(factory, rt::EMPTY.as_ptr() as *const [i8; 1], allocation_type::kYoung);
    (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(1);
    let mut i = depth.wrapping_sub(1);
    while i >= 0 {
        let block = ConsStringGenerationData::block(data, i);
        let next = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, block, answer, allocation_type::kYoung).ToHandleChecked();
        if IsConsString(next.internal_op_deref_const_a21ff().base) {
            (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(1);
        }
        (*data).stats_.chars_ = (*data)
            .stats_
            .chars_
            .wrapping_add(String_::length(block.internal_op_arrow_const_e867b().op_arrow()) as i32);
        answer = next;
        i = i.wrapping_sub(1);
    }
    (*data).stats_.right_traversals_ = (*data).stats_.leaves_.wrapping_sub(2);
    answer
}

pub unsafe fn ConstructBalancedHelper(data: *mut ConsStringGenerationData, from: i32, to: i32) -> Handle<String_> {
    let factory = crate::src::execution::isolate::Isolate::factory((*data).isolate_);
    rt::check!(to > from, V8_Fatal, c"to > from");
    if to.wrapping_sub(from) == 1 {
        (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
            ConsStringGenerationData::block(data, from).internal_op_arrow_const_e867b().op_arrow(),
        ) as i32);
        return ConsStringGenerationData::block(data, from);
    }
    if to.wrapping_sub(from) == 2 {
        (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
            ConsStringGenerationData::block(data, from).internal_op_arrow_const_e867b().op_arrow(),
        ) as i32);
        (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
            ConsStringGenerationData::block(data, from.wrapping_add(1)).internal_op_arrow_const_e867b().op_arrow(),
        ) as i32);
        return FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, ConsStringGenerationData::block(data, from), ConsStringGenerationData::block(data, from.wrapping_add(1)), allocation_type::kYoung).ToHandleChecked();
    }
    let part1 = ConstructBalancedHelper(data, from, from.wrapping_add(to.wrapping_sub(from) / 2));
    let part2 = ConstructBalancedHelper(data, from.wrapping_add(to.wrapping_sub(from) / 2), to);
    if IsConsString(part1.internal_op_deref_const_a21ff().base) {
        (*data).stats_.left_traversals_ = (*data).stats_.left_traversals_.wrapping_add(1);
    }
    if IsConsString(part2.internal_op_deref_const_a21ff().base) {
        (*data).stats_.right_traversals_ = (*data).stats_.right_traversals_.wrapping_add(1);
    }
    FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(
        factory as *mut FactoryBase<Factory>,
        part1,
        part2,
        allocation_type::kYoung,
    )
    .ToHandleChecked()
}

pub unsafe fn ConstructBalanced(data: *mut ConsStringGenerationData, depth: i32) -> Handle<String_> {
    let string = ConstructBalancedHelper(data, 0, depth);
    (*data).stats_.leaves_ =
        (*data).stats_.left_traversals_.wrapping_add((*data).stats_.right_traversals_).wrapping_add(2);
    string
}

pub unsafe fn Traverse(s1: DirectHandle<String_>, s2: DirectHandle<String_>) {
    let mut i: i32 = 0;
    rt::local!(character_stream_1, StringCharacterStream);
    StringCharacterStream::ctor(character_stream_1, s1.internal_op_deref_const_6bcd5(), 0);
    let _character_stream_1 = rt::guard(character_stream_1);
    rt::local!(character_stream_2, StringCharacterStream);
    StringCharacterStream::ctor(character_stream_2, s2.internal_op_deref_const_6bcd5(), 0);
    let _character_stream_2 = rt::guard(character_stream_2);
    while StringCharacterStream::HasMore(character_stream_1) {
        rt::check!(StringCharacterStream::HasMore(character_stream_2), V8_Fatal, c"character_stream_2.HasMore()");
        let c = StringCharacterStream::GetNext(character_stream_1);
        let _cmp = base_CmpEQImpl_T_T_424_eb435(c, StringCharacterStream::GetNext(character_stream_2));
        rt::check!(_cmp, V8_Fatal, c"c == character_stream_2.GetNext()");
        i = i.wrapping_add(1);
    }
    rt::check!(!StringCharacterStream::HasMore(character_stream_1), V8_Fatal, c"!character_stream_1.HasMore()");
    rt::check!(!StringCharacterStream::HasMore(character_stream_2), V8_Fatal, c"!character_stream_2.HasMore()");
    let _cmp =
        base_CmpEQImpl_T_i32_455_c5fa3(String_::length(s1.op_arrow().internal_op_arrow_const_e867b().op_arrow()), i);
    rt::check!(_cmp, V8_Fatal, c"s1->length() == i");
    let _cmp =
        base_CmpEQImpl_T_i32_455_c5fa3(String_::length(s2.op_arrow().internal_op_arrow_const_e867b().op_arrow()), i);
    rt::check!(_cmp, V8_Fatal, c"s2->length() == i");
}

pub unsafe fn TraverseFirst(s1: DirectHandle<String_>, s2: DirectHandle<String_>, chars: i32) {
    let mut i: i32 = 0;
    rt::local!(character_stream_1, StringCharacterStream);
    StringCharacterStream::ctor(character_stream_1, s1.internal_op_deref_const_6bcd5(), 0);
    let _character_stream_1 = rt::guard(character_stream_1);
    rt::local!(character_stream_2, StringCharacterStream);
    StringCharacterStream::ctor(character_stream_2, s2.internal_op_deref_const_6bcd5(), 0);
    let _character_stream_2 = rt::guard(character_stream_2);
    while StringCharacterStream::HasMore(character_stream_1) && i < chars {
        rt::check!(StringCharacterStream::HasMore(character_stream_2), V8_Fatal, c"character_stream_2.HasMore()");
        let c = StringCharacterStream::GetNext(character_stream_1);
        let _cmp = base_CmpEQImpl_T_T_424_eb435(c, StringCharacterStream::GetNext(character_stream_2));
        rt::check!(_cmp, V8_Fatal, c"c == character_stream_2.GetNext()");
        i = i.wrapping_add(1);
    }
    String_::Get(
        s1.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        String_::length(s1.op_arrow().internal_op_arrow_const_e867b().op_arrow()).wrapping_sub(1),
    );
    String_::Get(
        s2.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        String_::length(s2.op_arrow().internal_op_arrow_const_e867b().op_arrow()).wrapping_sub(1),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Traverse_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Traverse_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_Traverse_Test),
    pub delete: unsafe fn(*mut StringsTest_Traverse_Test),
    pub SetUp: unsafe fn(*mut StringsTest_Traverse_Test),
    pub TearDown: unsafe fn(*mut StringsTest_Traverse_Test),
    pub TestBody: unsafe fn(*mut StringsTest_Traverse_Test),
    pub Setup: unsafe fn(*mut StringsTest_Traverse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_Traverse_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_Traverse_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_Traverse_Test_vtable {
            destroy: StringsTest_Traverse_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_Traverse_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_Traverse_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_Traverse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const StringsTest_Traverse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::printf(c"TestTraverse\n".as_ptr(), rt::va!());
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        rt::local!(data, ConsStringGenerationData);
        ConsStringGenerationData::ctor(data, isolate, false);
        let flat = ConstructBalanced(data, DEEP_DEPTH);
        String_::Flatten_String__Handle(isolate, flat, allocation_type::kYoung);
        let left_asymmetric = ConstructLeft(data, DEEP_DEPTH);
        let right_asymmetric = ConstructRight(data, DEEP_DEPTH);
        let symmetric = ConstructBalanced(data, DEEP_DEPTH);
        rt::printf(c"1\n".as_ptr(), rt::va!());
        Traverse(
            DirectHandle::<String_>::internal_new_T_674_f08ef(flat),
            DirectHandle::<String_>::internal_new_T_674_f08ef(symmetric),
        );
        rt::printf(c"2\n".as_ptr(), rt::va!());
        Traverse(
            DirectHandle::<String_>::internal_new_T_674_f08ef(flat),
            DirectHandle::<String_>::internal_new_T_674_f08ef(left_asymmetric),
        );
        rt::printf(c"3\n".as_ptr(), rt::va!());
        Traverse(
            DirectHandle::<String_>::internal_new_T_674_f08ef(flat),
            DirectHandle::<String_>::internal_new_T_674_f08ef(right_asymmetric),
        );
        rt::printf(c"4\n".as_ptr(), rt::va!());
        let left_deep_asymmetric = ConstructLeft(data, SUPER_DEEP_DEPTH);
        let right_deep_asymmetric =
            DirectHandle::<String_>::internal_new_T_674_f08ef(ConstructRight(data, SUPER_DEEP_DEPTH));
        rt::printf(c"5\n".as_ptr(), rt::va!());
        TraverseFirst(
            DirectHandle::<String_>::internal_new_T_674_f08ef(left_asymmetric),
            DirectHandle::<String_>::internal_new_T_674_f08ef(left_deep_asymmetric),
            1050,
        );
        rt::printf(c"6\n".as_ptr(), rt::va!());
        TraverseFirst(DirectHandle::<String_>::internal_new_T_674_f08ef(left_asymmetric), right_deep_asymmetric, 65536);
        rt::printf(c"7\n".as_ptr(), rt::va!());
        String_::Flatten_String__Handle(isolate, left_asymmetric, allocation_type::kYoung);
        rt::printf(c"10\n".as_ptr(), rt::va!());
        Traverse(
            DirectHandle::<String_>::internal_new_T_674_f08ef(flat),
            DirectHandle::<String_>::internal_new_T_674_f08ef(left_asymmetric),
        );
        rt::printf(c"11\n".as_ptr(), rt::va!());
        String_::Flatten_String__Handle(isolate, right_asymmetric, allocation_type::kYoung);
        rt::printf(c"12\n".as_ptr(), rt::va!());
        Traverse(
            DirectHandle::<String_>::internal_new_T_674_f08ef(flat),
            DirectHandle::<String_>::internal_new_T_674_f08ef(right_asymmetric),
        );
        rt::printf(c"14\n".as_ptr(), rt::va!());
        String_::Flatten_String__Handle(isolate, symmetric, allocation_type::kYoung);
        rt::printf(c"15\n".as_ptr(), rt::va!());
        Traverse(
            DirectHandle::<String_>::internal_new_T_674_f08ef(flat),
            DirectHandle::<String_>::internal_new_T_674_f08ef(symmetric),
        );
        rt::printf(c"16\n".as_ptr(), rt::va!());
        String_::Flatten_String__Handle(isolate, left_deep_asymmetric, allocation_type::kYoung);
        rt::printf(c"18\n".as_ptr(), rt::va!());
    }
}

pub static StringsTest_Traverse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_Traverse_Test_test_info_() {
    *StringsTest_Traverse_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_73f7_573f7);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Traverse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                569,
            ),
            __Cr_unique_ptr_73f7_573f7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_Traverse_Test>>(TestFactoryImpl::<
                    StringsTest_Traverse_Test,
                >::internal_new_e1b55(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_Traverse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ConsStringWithEmptyFirstFlatten_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ConsStringWithEmptyFirstFlatten_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_ConsStringWithEmptyFirstFlatten_Test),
    pub delete: unsafe fn(*mut StringsTest_ConsStringWithEmptyFirstFlatten_Test),
    pub SetUp: unsafe fn(*mut StringsTest_ConsStringWithEmptyFirstFlatten_Test),
    pub TearDown: unsafe fn(*mut StringsTest_ConsStringWithEmptyFirstFlatten_Test),
    pub TestBody: unsafe fn(*mut StringsTest_ConsStringWithEmptyFirstFlatten_Test),
    pub Setup:
        unsafe fn(*mut StringsTest_ConsStringWithEmptyFirstFlatten_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_ConsStringWithEmptyFirstFlatten_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_ConsStringWithEmptyFirstFlatten_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_ConsStringWithEmptyFirstFlatten_Test_vtable {
        destroy: StringsTest_ConsStringWithEmptyFirstFlatten_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_ConsStringWithEmptyFirstFlatten_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_ConsStringWithEmptyFirstFlatten_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_ConsStringWithEmptyFirstFlatten_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_ConsStringWithEmptyFirstFlatten_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::printf(c"ConsStringWithEmptyFirstFlatten\n".as_ptr(), rt::va!());
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let initial_fst = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"fst012345".as_ptr(),
            allocation_type::kYoung,
        );
        let initial_snd = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"snd012345".as_ptr(),
            allocation_type::kYoung,
        );
        let str_ = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>, initial_fst, initial_snd, allocation_type::kYoung).ToHandleChecked();
        rt::check!(IsConsString(str_.internal_op_deref_const_a21ff().base), V8_Fatal, c"IsConsString(*str)");
        let cons =
            internal_Cast_T_SourceLocation_520_d4b93::<String_, ConsString>(str_, SourceLocation::CurrentIfDebug());
        let initial_length = String_::length(cons.internal_op_arrow_const_e867b().op_arrow() as *const String_) as i32;
        // set_first / set_second does not update the length (which the heap verifier
        // checks), so we need to ensure the length stays the same.

        let new_fst = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(crate::src::execution::isolate::Isolate::factory(
                isolate,
            ) as *mut FactoryBase<Factory>),
        );
        let new_snd = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"snd012345012345678".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        ConsString::set_first(
            cons.internal_op_arrow_const_e867b().op_arrow(),
            new_fst.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        ConsString::set_second(
            cons.internal_op_arrow_const_e867b().op_arrow(),
            new_snd.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        rt::check!(!ConsString::IsFlat(cons.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"!cons->IsFlat()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            initial_length,
            String_::length(new_fst.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .wrapping_add(String_::length(new_snd.op_arrow().internal_op_arrow_const_e867b().op_arrow())),
        );
        rt::check!(_cmp, V8_Fatal, c"initial_length == new_fst->length() + new_snd->length()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            initial_length,
            String_::length(cons.internal_op_arrow_const_e867b().op_arrow() as *const String_),
        );
        rt::check!(_cmp, V8_Fatal, c"initial_length == cons->length()");
        // Make sure Flatten doesn't alloc a new string.
        let flat = DirectHandle::<String_>::internal_new_T_674_f08ef(String_::Flatten_ConsString_Handle(
            isolate,
            cons,
            allocation_type::kYoung,
        ));
        rt::check!(
            String_::IsFlat(flat.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"flat->IsFlat()"
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            initial_length,
            String_::length(flat.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"initial_length == flat->length()");
    }
}

pub static StringsTest_ConsStringWithEmptyFirstFlatten_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_ConsStringWithEmptyFirstFlatten_Test_test_info_() {
    *StringsTest_ConsStringWithEmptyFirstFlatten_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ab9);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConsStringWithEmptyFirstFlatten".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    610,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                610,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                610,
            ),
            unique_ptr_4ab9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_ConsStringWithEmptyFirstFlatten_Test>>(
                    TestFactoryImpl::<StringsTest_ConsStringWithEmptyFirstFlatten_Test>::internal_new_f5002(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_ConsStringWithEmptyFirstFlatten_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn VerifyCharacterStream(
    flat_string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    cons_string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
) {
    // Do not want to test ConString traversal on flat string.
    rt::check!(
        String_::IsFlat(flat_string.op_arrow()) && !IsConsString(flat_string.base),
        V8_Fatal,
        c"flat_string->IsFlat() && !IsConsString(flat_string)"
    );
    rt::check!(IsConsString(cons_string.base), V8_Fatal, c"IsConsString(cons_string)");
    // TODO(dcarney) Test stream reset as well.
    let length = String_::length(flat_string.op_arrow()) as i32;
    // Iterate start search in multiple places in the string.
    let outer_iterations: i32 = if length > 20 { 20 } else { length };
    let mut j: i32 = 0;
    while j <= outer_iterations {
        {
            let mut offset: i32 = rt::div(length.wrapping_mul(j), outer_iterations);
            if offset < 0 {
                offset = 0;
            }
            // Want to test the offset == length case.
            if offset > length {
                offset = length;
            }
            rt::local!(flat_stream, StringCharacterStream);
            StringCharacterStream::ctor(flat_stream, flat_string, offset as u32);
            let _flat_stream = rt::guard(flat_stream);
            rt::local!(cons_stream, StringCharacterStream);
            StringCharacterStream::ctor(cons_stream, cons_string, offset as u32);
            let _cons_stream = rt::guard(cons_stream);
            for i in offset..length {
                let c = String_::Get(flat_string.op_arrow(), i as u32);
                rt::check!(StringCharacterStream::HasMore(flat_stream), V8_Fatal, c"flat_stream.HasMore()");
                rt::check!(StringCharacterStream::HasMore(cons_stream), V8_Fatal, c"cons_stream.HasMore()");
                let _cmp = base_CmpEQImpl_T_T_424_eb435(c, StringCharacterStream::GetNext(flat_stream));
                rt::check!(_cmp, V8_Fatal, c"c == flat_stream.GetNext()");
                let _cmp = base_CmpEQImpl_T_T_424_eb435(c, StringCharacterStream::GetNext(cons_stream));
                rt::check!(_cmp, V8_Fatal, c"c == cons_stream.GetNext()");
            }
            rt::check!(!StringCharacterStream::HasMore(flat_stream), V8_Fatal, c"!flat_stream.HasMore()");
            rt::check!(!StringCharacterStream::HasMore(cons_stream), V8_Fatal, c"!cons_stream.HasMore()");
        }
        j = j.wrapping_add(1);
    }
}

pub unsafe fn TestStringCharacterStream_fn(
    isolate: *mut crate::src::execution::isolate::Isolate,
    build: Option<unsafe fn(i32, *mut ConsStringGenerationData) -> DirectHandle<String_>>,
    test_cases: i32,
) {
    rt::local!(gc_global, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(gc_global, &raw mut (*v8_flags.p()).gc_global, true);
    let _gc_global = rt::guard(gc_global);
    let _outer_scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
    rt::local!(data, ConsStringGenerationData);
    ConsStringGenerationData::ctor(data, isolate, true);
    for i in 0..test_cases {
        rt::printf(c"%d\n".as_ptr(), rt::va!(i));
        let _inner_scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        let _always_allocate =
            rt::scoped(AlwaysAllocateScopeForTesting::new(crate::src::execution::isolate::Isolate::heap(isolate)));
        // Build flat version of cons string.
        let flat_string: DirectHandle<String_> = rt::known(build)(i, data);
        rt::local!(flat_string_stats, ConsStringStats);
        ConsStringStats::ctor(flat_string_stats);
        AccumulateStats_DirectHandle_String_(flat_string, flat_string_stats);
        // Flatten string.
        String_::Flatten_String__DirectHandle(isolate, flat_string, allocation_type::kYoung);
        // Build unflattened version of cons string to test.
        let cons_string: DirectHandle<String_> = rt::known(build)(i, data);
        rt::local!(cons_string_stats, ConsStringStats);
        ConsStringStats::ctor(cons_string_stats);
        AccumulateStats_DirectHandle_String_(cons_string, cons_string_stats);
        // Full verify of cons string.
        ConsStringStats::VerifyEqual(cons_string_stats, flat_string_stats);
        ConsStringStats::VerifyEqual(cons_string_stats, &raw const (*data).stats_);
        VerifyConsString(cons_string, data);
        // TODO(leszeks): Remove Tagged cast when .first() returns a Tagged.
        let flat_string_ptr: internal_Tagged_c3d49<String_, Tagged_HeapObject> =
            if IsConsString(flat_string.internal_op_deref_const_6bcd5().base) {
                ConsString::first(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                        flat_string.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            } else {
                flat_string.internal_op_deref_const_6bcd5()
            };
        VerifyCharacterStream(flat_string_ptr, cons_string.internal_op_deref_const_6bcd5());
    }
}

pub const kCharacterStreamNonRandomCases: i32 = 8;

pub unsafe fn BuildEdgeCaseConsString(test_case: i32, data: *mut ConsStringGenerationData) -> DirectHandle<String_> {
    let isolate = (*data).isolate_;
    let factory = crate::src::execution::isolate::Isolate::factory(isolate);
    ConsStringGenerationData::Reset(data);
    match test_case {
        0 => return DirectHandle::<String_>::internal_new_T_674_f08ef(ConstructBalanced(data, 71)),
        1 => return DirectHandle::<String_>::internal_new_T_674_f08ef(ConstructLeft(data, 71)),
        2 => return DirectHandle::<String_>::internal_new_T_674_f08ef(ConstructRight(data, 71)),
        3 => return DirectHandle::<String_>::internal_new_T_674_f08ef(ConstructLeft(data, 10)),
        4 => return DirectHandle::<String_>::internal_new_T_674_f08ef(ConstructRight(data, 10)),
        5 => {
            // 2 element balanced tree.
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 0).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 1).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(2);
            return DirectHandle::<String_>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, ConsStringGenerationData::block(data, 0), ConsStringGenerationData::block(data, 1), allocation_type::kYoung).ToHandleChecked());
        }
        6 => {
            // Simple flattened tree.
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 0).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 1).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(2);
            (*data).stats_.empty_leaves_ = (*data).stats_.empty_leaves_.wrapping_add(1);
            let string = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, ConsStringGenerationData::block(data, 0), ConsStringGenerationData::block(data, 1), allocation_type::kYoung).ToHandleChecked();
            String_::Flatten_String__Handle(isolate, string, allocation_type::kYoung);
            return DirectHandle::<String_>::internal_new_T_674_f08ef(string);
        }
        7 => {
            // Left node flattened.
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 0).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 1).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 2).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(3);
            (*data).stats_.empty_leaves_ = (*data).stats_.empty_leaves_.wrapping_add(1);
            (*data).stats_.left_traversals_ = (*data).stats_.left_traversals_.wrapping_add(1);
            let left = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, ConsStringGenerationData::block(data, 0), ConsStringGenerationData::block(data, 1), allocation_type::kYoung).ToHandleChecked();
            String_::Flatten_String__Handle(isolate, left, allocation_type::kYoung);
            return DirectHandle::<String_>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, left, ConsStringGenerationData::block(data, 2), allocation_type::kYoung).ToHandleChecked());
        }
        8 => {
            // Left node and right node flattened.
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 0).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 1).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 2).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.chars_ = (*data).stats_.chars_.wrapping_add(String_::length(
                ConsStringGenerationData::block(data, 3).internal_op_arrow_const_e867b().op_arrow(),
            ) as i32);
            (*data).stats_.leaves_ = (*data).stats_.leaves_.wrapping_add(4);
            (*data).stats_.empty_leaves_ = (*data).stats_.empty_leaves_.wrapping_add(2);
            (*data).stats_.left_traversals_ = (*data).stats_.left_traversals_.wrapping_add(1);
            (*data).stats_.right_traversals_ = (*data).stats_.right_traversals_.wrapping_add(1);
            let left = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, ConsStringGenerationData::block(data, 0), ConsStringGenerationData::block(data, 1), allocation_type::kYoung).ToHandleChecked();
            String_::Flatten_String__Handle(isolate, left, allocation_type::kYoung);
            let right = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, ConsStringGenerationData::block(data, 2), ConsStringGenerationData::block(data, 2), allocation_type::kYoung).ToHandleChecked();
            String_::Flatten_String__Handle(isolate, right, allocation_type::kYoung);
            return DirectHandle::<String_>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, left, right, allocation_type::kYoung).ToHandleChecked());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringCharacterStreamEdgeCases_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringCharacterStreamEdgeCases_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_StringCharacterStreamEdgeCases_Test),
    pub delete: unsafe fn(*mut StringsTest_StringCharacterStreamEdgeCases_Test),
    pub SetUp: unsafe fn(*mut StringsTest_StringCharacterStreamEdgeCases_Test),
    pub TearDown: unsafe fn(*mut StringsTest_StringCharacterStreamEdgeCases_Test),
    pub TestBody: unsafe fn(*mut StringsTest_StringCharacterStreamEdgeCases_Test),
    pub Setup:
        unsafe fn(*mut StringsTest_StringCharacterStreamEdgeCases_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_StringCharacterStreamEdgeCases_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_StringCharacterStreamEdgeCases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_StringCharacterStreamEdgeCases_Test_vtable {
        destroy: StringsTest_StringCharacterStreamEdgeCases_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_StringCharacterStreamEdgeCases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_StringCharacterStreamEdgeCases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_StringCharacterStreamEdgeCases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_StringCharacterStreamEdgeCases_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::printf(c"TestStringCharacterStreamEdgeCases\n".as_ptr(), rt::va!());
        TestStringCharacterStream_fn(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(BuildEdgeCaseConsString),
            kCharacterStreamNonRandomCases,
        );
    }
}

pub static StringsTest_StringCharacterStreamEdgeCases_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_StringCharacterStreamEdgeCases_Test_test_info_() {
    *StringsTest_StringCharacterStreamEdgeCases_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33b3);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringCharacterStreamEdgeCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    798,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                798,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                798,
            ),
            unique_ptr_33b3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_StringCharacterStreamEdgeCases_Test>>(
                    TestFactoryImpl::<StringsTest_StringCharacterStreamEdgeCases_Test>::internal_new_5ffdd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_StringCharacterStreamEdgeCases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub const kBalances: i32 = 3;

pub const kTreeLengths: i32 = 4;

pub const kEmptyLeaves: i32 = 4;

pub const kUniqueRandomParameters: i32 = kBalances * kTreeLengths * kEmptyLeaves;

pub unsafe fn InitializeGenerationData(mut test_case: i32, data: *mut ConsStringGenerationData) {
    // Clear the settings and reinit the rng.
    ConsStringGenerationData::Reset(data);
    // Spin up the rng to a known location that is unique per test.
    for _ in 0..test_case.wrapping_mul(InitializeGenerationData_kPerTestJump) {
        MyRandomNumberGenerator::next(&raw mut (*data).rng_);
    }
    // Choose balanced, left or right heavy trees.
    match test_case % kBalances {
        0 => {
            // Nothing to do.  Already balanced.
        }
        1 => {
            // Left balanced.
            (*data).leftness_ = 0.90;
            (*data).rightness_ = 0.15;
        }
        2 => {
            // Right balanced.
            (*data).leftness_ = 0.15;
            (*data).rightness_ = 0.90;
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    // Must remove the influence of the above decision.
    test_case = test_case / kBalances;
    // Choose tree length.
    match test_case % kTreeLengths {
        0 => {
            (*data).max_leaves_ = 16;
            (*data).early_termination_threshold_ = 0.2;
        }
        1 => {
            (*data).max_leaves_ = 50;
            (*data).early_termination_threshold_ = 0.05;
        }
        2 => {
            (*data).max_leaves_ = 500;
            (*data).early_termination_threshold_ = 0.03;
        }
        3 => {
            (*data).max_leaves_ = 5000;
            (*data).early_termination_threshold_ = 0.001;
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    // Must remove the influence of the above decision.
    test_case = test_case / kTreeLengths;
    // Choose how much we allow empty nodes, including not at all.
    (*data).empty_leaf_threshold_ = 0.03 * (test_case % kEmptyLeaves) as f64;
}

/// Spin up the rng to a known location that is unique per test.
pub const InitializeGenerationData_kPerTestJump: i32 = 501;

pub unsafe fn BuildRandomConsString(test_case: i32, data: *mut ConsStringGenerationData) -> DirectHandle<String_> {
    InitializeGenerationData(test_case, data);
    DirectHandle::<String_>::internal_new_T_674_f08ef(ConstructRandomString(data, 200))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringCharacterStreamRandom_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringCharacterStreamRandom_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_StringCharacterStreamRandom_Test),
    pub delete: unsafe fn(*mut StringsTest_StringCharacterStreamRandom_Test),
    pub SetUp: unsafe fn(*mut StringsTest_StringCharacterStreamRandom_Test),
    pub TearDown: unsafe fn(*mut StringsTest_StringCharacterStreamRandom_Test),
    pub TestBody: unsafe fn(*mut StringsTest_StringCharacterStreamRandom_Test),
    pub Setup: unsafe fn(*mut StringsTest_StringCharacterStreamRandom_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_StringCharacterStreamRandom_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_StringCharacterStreamRandom_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_StringCharacterStreamRandom_Test_vtable {
        destroy: StringsTest_StringCharacterStreamRandom_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_StringCharacterStreamRandom_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_StringCharacterStreamRandom_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_StringCharacterStreamRandom_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_StringCharacterStreamRandom_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::printf(c"StringCharacterStreamRandom\n".as_ptr(), rt::va!());
        TestStringCharacterStream_fn(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(BuildRandomConsString),
            kUniqueRandomParameters * 7,
        );
    }
}

pub static StringsTest_StringCharacterStreamRandom_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_StringCharacterStreamRandom_Test_test_info_() {
    *StringsTest_StringCharacterStreamRandom_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12a8);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringCharacterStreamRandom".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    873,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                873,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                873,
            ),
            unique_ptr_12a8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_StringCharacterStreamRandom_Test>>(
                    TestFactoryImpl::<StringsTest_StringCharacterStreamRandom_Test>::internal_new_737db(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_StringCharacterStreamRandom_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub const kDeepOneByteDepth: i32 = 100000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_DeepOneByte_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_DeepOneByte_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_DeepOneByte_Test),
    pub delete: unsafe fn(*mut StringsTest_DeepOneByte_Test),
    pub SetUp: unsafe fn(*mut StringsTest_DeepOneByte_Test),
    pub TearDown: unsafe fn(*mut StringsTest_DeepOneByte_Test),
    pub TestBody: unsafe fn(*mut StringsTest_DeepOneByte_Test),
    pub Setup: unsafe fn(*mut StringsTest_DeepOneByte_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_DeepOneByte_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_DeepOneByte_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_DeepOneByte_Test_vtable {
            destroy: StringsTest_DeepOneByte_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_DeepOneByte_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_DeepOneByte_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_DeepOneByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const StringsTest_DeepOneByte_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = crate::src::execution::isolate::Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let foo = NewArray::<i8>(kDeepOneByteDepth as usize);
        for i in 0..kDeepOneByteDepth {
            *foo.offset(i as isize) = *c"foo ".as_ptr().offset((i % 4) as isize);
        }
        let mut string = FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            factory as *mut FactoryBase<Factory>,
            OneByteVector_usize(foo, kDeepOneByteDepth as usize),
            allocation_type::kYoung,
        )
        .ToHandleChecked();
        let foo_string =
            Factory::NewStringFromStaticChars::<4>(factory, c"foo".as_ptr() as *const [i8; 4], allocation_type::kYoung);
        let mut i: i32 = 0;
        while i < kDeepOneByteDepth {
            string = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, string, foo_string, allocation_type::kYoung).ToHandleChecked();
            i = i.wrapping_add(10);
        }
        let flat_string = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, string, foo_string, allocation_type::kYoung).ToHandleChecked();
        String_::Flatten_String__Handle(isolate, flat_string, allocation_type::kYoung);
        for _ in 0..500i32 {
            TraverseFirst(
                DirectHandle::<String_>::internal_new_T_674_f08ef(flat_string),
                DirectHandle::<String_>::internal_new_T_674_f08ef(string),
                kDeepOneByteDepth,
            );
        }
        internal_DeleteArray_T_63_f1433::<i8>(foo);
    }
}

pub static StringsTest_DeepOneByte_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_DeepOneByte_Test_test_info_() {
    *StringsTest_DeepOneByte_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d308);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeepOneByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    881,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                881,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                881,
            ),
            unique_ptr_d308::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_DeepOneByte_Test>>(TestFactoryImpl::<
                    StringsTest_DeepOneByte_Test,
                >::internal_new_52237(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_DeepOneByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Utf8Conversion_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Utf8Conversion_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_Utf8Conversion_Test),
    pub delete: unsafe fn(*mut StringsTest_Utf8Conversion_Test),
    pub SetUp: unsafe fn(*mut StringsTest_Utf8Conversion_Test),
    pub TearDown: unsafe fn(*mut StringsTest_Utf8Conversion_Test),
    pub TestBody: unsafe fn(*mut StringsTest_Utf8Conversion_Test),
    pub Setup: unsafe fn(*mut StringsTest_Utf8Conversion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_Utf8Conversion_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_Utf8Conversion_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_Utf8Conversion_Test_vtable {
            destroy: StringsTest_Utf8Conversion_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_Utf8Conversion_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_Utf8Conversion_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_Utf8Conversion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_Utf8Conversion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Smoke test for converting strings to utf-8.
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        // A simple one-byte string
        let one_byte_string: *const i8 = c"abcdef12345".as_ptr();
        let len = crate::include::v8_primitive::String_::Utf8Length(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&MaybeLocal::<
                crate::include::v8_primitive::String_,
            >::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                    one_byte_string,
                    new_string_type::kNormal,
                    rt::strlen(one_byte_string) as i32,
                ),
            )),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        );
        let _cmp = CmpEQImpl_usize_usize(rt::strlen(one_byte_string), len);
        rt::check!(_cmp, V8_Fatal, c"strlen(one_byte_string) == len");
        // A mixed one-byte and two-byte string
        // U+02E4 -> CB A4
        // U+0064 -> 64
        // U+12E4 -> E1 8B A4
        // U+0030 -> 30
        // U+3045 -> E3 81 85
        // The characters we expect to be output
        // The number of bytes expected to be written for each length
        let mixed = MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
            &mut crate::include::v8_primitive::String_::NewFromTwoByte(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                StringsTest_Utf8Conversion_Test_TestBody_mixed_string.p() as *const u16,
                new_string_type::kNormal,
                5,
            ),
        );
        let _cmp = CmpEQImpl_i32_usize(
            10,
            crate::include::v8_primitive::String_::Utf8Length(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const mixed),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"10 == mixed->Utf8Length(v8_isolate())");
        // Try encoding the string with all capacities
        rt::local!(buffer, [i8; 11]);
        let kNoChar: i8 = -1;
        let mut i: i32 = 0;
        while i <= 10 {
            // Clear the buffer before reusing it
            for j in 0..11i32 {
                *(buffer as *mut i8).offset(j as isize) = kNoChar;
            }
            let written = crate::include::v8_primitive::String_::WriteUtf8(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const mixed),
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                buffer as *mut i8,
                i as usize,
                String__WriteFlags::kNone as i32,
                std::ptr::null_mut::<usize>(),
            );
            let _cmp = CmpEQImpl_usize(
                *(StringsTest_Utf8Conversion_Test_TestBody_lengths.p() as *const u32).offset(i as isize),
                written,
            );
            rt::check!(_cmp, V8_Fatal, c"lengths[i] == written");
            // Check that the contents are correct
            for j in 0..*(StringsTest_Utf8Conversion_Test_TestBody_lengths.p() as *const u32).offset(i as isize) {
                let _cmp = base_CmpEQImpl_T_T_424_16181(
                    *(StringsTest_Utf8Conversion_Test_TestBody_as_utf8.p() as *const u8).offset(j as isize),
                    *(buffer as *mut i8).offset(j as isize) as u8,
                );
                rt::check!(_cmp, V8_Fatal, c"as_utf8[j] == static_cast<unsigned char>(buffer[j])");
            }
            // Check that the rest of the buffer hasn't been touched
            for j in *(StringsTest_Utf8Conversion_Test_TestBody_lengths.p() as *const u32).offset(i as isize)..11 {
                let _cmp = CmpEQImpl_i8_i8(kNoChar, *(buffer as *mut i8).offset(j as isize));
                rt::check!(_cmp, V8_Fatal, c"kNoChar == buffer[j]");
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static StringsTest_Utf8Conversion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_Utf8Conversion_Test_test_info_() {
    *StringsTest_Utf8Conversion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0856);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8Conversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    908,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                908,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                908,
            ),
            unique_ptr_0856::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_Utf8Conversion_Test>>(TestFactoryImpl::<
                    StringsTest_Utf8Conversion_Test,
                >::internal_new_f9ef6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_Utf8Conversion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// A mixed one-byte and two-byte string
/// U+02E4 -> CB A4
/// U+0064 -> 64
/// U+12E4 -> E1 8B A4
/// U+0030 -> 30
/// U+3045 -> E3 81 85
pub static StringsTest_Utf8Conversion_Test_TestBody_mixed_string: rt::Const<[u16; 5]> =
    rt::Const::new([0x02E4, 0x0064, 0x12E4, 0x0030, 0x3045]);

/// The characters we expect to be output
pub static StringsTest_Utf8Conversion_Test_TestBody_as_utf8: rt::Const<[u8; 10]> =
    rt::Const::new([0xCB, 0xA4, 0x64, 0xE1, 0x8B, 0xA4, 0x30, 0xE3, 0x81, 0x85]);

/// The number of bytes expected to be written for each length
pub static StringsTest_Utf8Conversion_Test_TestBody_lengths: rt::Const<[u32; 11]> =
    rt::Const::new([0, 0, 2, 3, 3, 3, 6, 7, 7, 7, 10]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Utf8ConversionPerf_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Utf8ConversionPerf_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_Utf8ConversionPerf_Test),
    pub delete: unsafe fn(*mut StringsTest_Utf8ConversionPerf_Test),
    pub SetUp: unsafe fn(*mut StringsTest_Utf8ConversionPerf_Test),
    pub TearDown: unsafe fn(*mut StringsTest_Utf8ConversionPerf_Test),
    pub TestBody: unsafe fn(*mut StringsTest_Utf8ConversionPerf_Test),
    pub Setup: unsafe fn(*mut StringsTest_Utf8ConversionPerf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_Utf8ConversionPerf_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_Utf8ConversionPerf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_Utf8ConversionPerf_Test_vtable {
        destroy: StringsTest_Utf8ConversionPerf_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_Utf8ConversionPerf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_Utf8ConversionPerf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_Utf8ConversionPerf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_Utf8ConversionPerf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Smoke test for converting strings to utf-8.
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let ascii_string = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"'abc'.repeat(1E6)".as_ptr(),
        )
        .v8_As_const_432_fa655::<crate::include::v8_primitive::String_>();
        let one_byte_string = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"'\\u0255\\u0254\\u0253'.repeat(1E6)".as_ptr(),
        )
        .v8_As_const_432_fa655::<crate::include::v8_primitive::String_>();
        let two_byte_string = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"'\\u2255\\u2254\\u2253'.repeat(1E6)".as_ptr(),
        )
        .v8_As_const_432_fa655::<crate::include::v8_primitive::String_>();
        let surrogate_string = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"'\\u{12345}\\u2244'.repeat(1E6)".as_ptr(),
        )
        .v8_As_const_432_fa655::<crate::include::v8_primitive::String_>();
        let size: i32 = rt::f64_to_i32(1E7f64);
        let buffer = rt::operator_new(rt::array_size::<i8>(4i32.wrapping_mul(size) as usize, 0)) as *mut i8;
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const ascii_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            size as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"ascii string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const ascii_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            size as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"ascii string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const ascii_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            4i32.wrapping_mul(size) as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"ascii string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const one_byte_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            size as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"one byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const one_byte_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            size as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"one byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const one_byte_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            4i32.wrapping_mul(size) as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"one byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const two_byte_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            size as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"two byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const two_byte_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            size as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"two byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const two_byte_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            4i32.wrapping_mul(size) as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"two byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const surrogate_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            size as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"surrogate string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const surrogate_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            size as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"surrogate string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const surrogate_string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer,
            4i32.wrapping_mul(size) as usize,
            String__WriteFlags::kNone as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"surrogate string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
        ElapsedTimer::Stop(&raw mut timer);
        if !buffer.is_null() {
            rt::operator_delete(buffer as *mut rt::c_void);
        }
    }
}

pub static StringsTest_Utf8ConversionPerf_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_Utf8ConversionPerf_Test_test_info_() {
    *StringsTest_Utf8ConversionPerf_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac59);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8ConversionPerf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    953,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                953,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                953,
            ),
            unique_ptr_ac59::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StringsTest_Utf8ConversionPerf_Test>>(TestFactoryImpl::<
                        StringsTest_Utf8ConversionPerf_Test,
                    >::internal_new_f9a5b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_Utf8ConversionPerf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ExternalShortStringAdd_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ExternalShortStringAdd_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_ExternalShortStringAdd_Test),
    pub delete: unsafe fn(*mut StringsTest_ExternalShortStringAdd_Test),
    pub SetUp: unsafe fn(*mut StringsTest_ExternalShortStringAdd_Test),
    pub TearDown: unsafe fn(*mut StringsTest_ExternalShortStringAdd_Test),
    pub TestBody: unsafe fn(*mut StringsTest_ExternalShortStringAdd_Test),
    pub Setup: unsafe fn(*mut StringsTest_ExternalShortStringAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_ExternalShortStringAdd_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_ExternalShortStringAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_ExternalShortStringAdd_Test_vtable {
        destroy: StringsTest_ExternalShortStringAdd_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_ExternalShortStringAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_ExternalShortStringAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_ExternalShortStringAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_ExternalShortStringAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        // Make sure we cover all always-flat lengths and at least one above.
        let _cmp =
            CmpGTImpl_i32_u32(StringsTest_ExternalShortStringAdd_Test_TestBody_kMaxLength, ConsString::kMinLength);
        rt::check!(_cmp, V8_Fatal, c"kMaxLength > i::ConsString::kMinLength");
        // Allocate two JavaScript arrays for holding short strings.
        let one_byte_external_strings = Array::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            StringsTest_ExternalShortStringAdd_Test_TestBody_kMaxLength + 1,
        );
        let non_one_byte_external_strings = Array::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            StringsTest_ExternalShortStringAdd_Test_TestBody_kMaxLength + 1,
        );
        // Generate short one-byte and two-byte external strings.
        let mut i: i32 = 0;
        while i <= StringsTest_ExternalShortStringAdd_Test_TestBody_kMaxLength {
            let one_byte = NewArray::<i8>(i.wrapping_add(1) as usize);
            for j in 0..i {
                *one_byte.offset(j as isize) = b'a' as i8;
            }
            // Terminating '\0' is left out on purpose. It is not required for external
            // string data.
            let one_byte_resource = rt::new_at(
                rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
                OneByteResource::new(one_byte, i as usize),
            );
            let one_byte_external_string = MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewExternalOneByte(
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                    one_byte_resource as *mut String__ExternalOneByteStringResource,
                ),
            );
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Array>::op_arrow(&raw const one_byte_external_strings) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<Integer>(Integer::New(
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                    i,
                )),
                Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(one_byte_external_string),
            ));
            let non_one_byte = NewArray::<u16>(i.wrapping_add(1) as usize);
            for j in 0..i {
                *non_one_byte.offset(j as isize) = 0x1234;
            }
            // Terminating '\0' is left out on purpose. It is not required for external
            // string data.
            let resource = rt::new_at(
                rt::operator_new(size_of::<Resource>()) as *mut Resource,
                Resource::new(non_one_byte, i as usize),
            );
            let non_one_byte_external_string = MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewExternalTwoByte(
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                    resource as *mut String__ExternalStringResource,
                ),
            );
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Array>::op_arrow(&raw const non_one_byte_external_strings) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Value>::new_T_373::<Integer>(Integer::New(
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                    i,
                )),
                Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(non_one_byte_external_string),
            ));
            i = i.wrapping_add(1);
        }
        // Add the arrays with the short external strings in the global object.
        let global = Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::v8_context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const global),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"external_one_byte".as_ptr(),
            )),
            Local::<Value>::new_T_373::<Array>(one_byte_external_strings),
        ));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const global),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"external_non_one_byte".as_ptr(),
            )),
            Local::<Value>::new_T_373::<Array>(non_one_byte_external_strings),
        ));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const global),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"max_length".as_ptr(),
            )),
            Local::<Value>::new_T_373::<Integer>(Integer::New(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                StringsTest_ExternalShortStringAdd_Test_TestBody_kMaxLength,
            )),
        ));
        // Add short external one-byte and two-byte strings checking the result.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    *StringsTest_ExternalShortStringAdd_Test_TestBody_source.p(),
                )),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == RunJS(source)->Int32Value(v8_context()).FromJust()");
    }
}

pub static StringsTest_ExternalShortStringAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_ExternalShortStringAdd_Test_test_info_() {
    *StringsTest_ExternalShortStringAdd_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f01b);
            string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ExternalShortStringAdd".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1056,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1056,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1056,
                ),
                unique_ptr_f01b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_ExternalShortStringAdd_Test>>(
                        TestFactoryImpl::<StringsTest_ExternalShortStringAdd_Test>::internal_new_e44d3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StringsTest_ExternalShortStringAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Make sure we cover all always-flat lengths and at least one above.
pub const StringsTest_ExternalShortStringAdd_Test_TestBody_kMaxLength: i32 = 20;

/// Add short external one-byte and two-byte strings checking the result.
pub static StringsTest_ExternalShortStringAdd_Test_TestBody_source: rt::Global<*const i8> = rt::Global::new(c"function test() {  var one_byte_chars = 'aaaaaaaaaaaaaaaaaaaa';  var non_one_byte_chars = '\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234';  if (one_byte_chars.length != max_length) return 1;  if (non_one_byte_chars.length != max_length) return 2;  var one_byte = Array(max_length + 1);  var non_one_byte = Array(max_length + 1);  for (var i = 0; i <= max_length; i++) {    one_byte[i] = one_byte_chars.substring(0, i);    non_one_byte[i] = non_one_byte_chars.substring(0, i);  };  for (var i = 0; i <= max_length; i++) {    if (one_byte[i] != external_one_byte[i]) return 3;    if (non_one_byte[i] != external_non_one_byte[i]) return 4;    for (var j = 0; j < i; j++) {      if (external_one_byte[i] !=          (external_one_byte[j] + external_one_byte[i - j])) return 5;      if (external_non_one_byte[i] !=          (external_non_one_byte[j] + external_non_one_byte[i - j])) return 6;      if (non_one_byte[i] != (non_one_byte[j] + non_one_byte[i - j])) return 7;      if (one_byte[i] != (one_byte[j] + one_byte[i - j])) return 8;      if (one_byte[i] != (external_one_byte[j] + one_byte[i - j])) return 9;      if (one_byte[i] != (one_byte[j] + external_one_byte[i - j])) return 10;      if (non_one_byte[i] !=          (external_non_one_byte[j] + non_one_byte[i - j])) return 11;      if (non_one_byte[i] !=          (non_one_byte[j] + external_non_one_byte[i - j])) return 12;    }  }  return 0;};test()".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ReplaceInvalidUtf8_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ReplaceInvalidUtf8_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_ReplaceInvalidUtf8_Test),
    pub delete: unsafe fn(*mut StringsTest_ReplaceInvalidUtf8_Test),
    pub SetUp: unsafe fn(*mut StringsTest_ReplaceInvalidUtf8_Test),
    pub TearDown: unsafe fn(*mut StringsTest_ReplaceInvalidUtf8_Test),
    pub TestBody: unsafe fn(*mut StringsTest_ReplaceInvalidUtf8_Test),
    pub Setup: unsafe fn(*mut StringsTest_ReplaceInvalidUtf8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_ReplaceInvalidUtf8_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_ReplaceInvalidUtf8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_ReplaceInvalidUtf8_Test_vtable {
        destroy: StringsTest_ReplaceInvalidUtf8_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_ReplaceInvalidUtf8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_ReplaceInvalidUtf8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_ReplaceInvalidUtf8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_ReplaceInvalidUtf8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let string = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"'ab\\ud800cd'".as_ptr(),
        )
        .v8_As_const_432_fa655::<crate::include::v8_primitive::String_>();
        rt::local!(buffer, [i8; 7]);
        rt::memset_inline(buffer as *mut rt::c_void, 0i32, 7usize);
        let mut size = crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer as *mut i8,
            7,
            String__WriteFlags::kReplaceInvalidUtf8 as i32,
            std::ptr::null_mut::<usize>(),
        );
        let _cmp = CmpEQImpl_i32_usize(7, size);
        rt::check!(_cmp, V8_Fatal, c"7 == size");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(c"ab�cd".as_ptr() as *const rt::c_void, buffer as *const rt::c_void, 7usize),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(\"\\x61\\x62\\xef\\xbf\\xbd\\x63\\x64\", buffer, 7)");
        rt::memset_inline(buffer as *mut rt::c_void, 0i32, 7usize);
        size = crate::include::v8_primitive::String_::WriteUtf8(
            Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const string),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            buffer as *mut i8,
            6,
            String__WriteFlags::kReplaceInvalidUtf8 as i32,
            std::ptr::null_mut::<usize>(),
        );
        let _cmp = CmpEQImpl_i32_usize(6, size);
        rt::check!(_cmp, V8_Fatal, c"6 == size");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(c"ab�c".as_ptr() as *const rt::c_void, buffer as *const rt::c_void, 6usize),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(\"\\x61\\x62\\xef\\xbf\\xbd\\x63\", buffer, 6)");
    }
}

pub static StringsTest_ReplaceInvalidUtf8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_ReplaceInvalidUtf8_Test_test_info_() {
    *StringsTest_ReplaceInvalidUtf8_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3995);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceInvalidUtf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1163,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1163,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1163,
            ),
            unique_ptr_3995::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StringsTest_ReplaceInvalidUtf8_Test>>(TestFactoryImpl::<
                        StringsTest_ReplaceInvalidUtf8_Test,
                    >::internal_new_1c64b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_ReplaceInvalidUtf8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_JSONStringifyWellFormed_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_JSONStringifyWellFormed_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_JSONStringifyWellFormed_Test),
    pub delete: unsafe fn(*mut StringsTest_JSONStringifyWellFormed_Test),
    pub SetUp: unsafe fn(*mut StringsTest_JSONStringifyWellFormed_Test),
    pub TearDown: unsafe fn(*mut StringsTest_JSONStringifyWellFormed_Test),
    pub TestBody: unsafe fn(*mut StringsTest_JSONStringifyWellFormed_Test),
    pub Setup: unsafe fn(*mut StringsTest_JSONStringifyWellFormed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_JSONStringifyWellFormed_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_JSONStringifyWellFormed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_JSONStringifyWellFormed_Test_vtable {
        destroy: StringsTest_JSONStringifyWellFormed_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_JSONStringifyWellFormed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_JSONStringifyWellFormed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_JSONStringifyWellFormed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_JSONStringifyWellFormed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let context =
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>);
        // Test some leading surrogates (U+D800 to U+DBFF).
        // U+D800
        let _cmp: bool = {
            rt::temp!(t_1, String__Utf8Value);
            base_CmpEQImpl_T_T_424_52daf(
                0,
                strcmp(
                    c"\"\\ud800\"".as_ptr(),
                    String__Utf8Value::op_deref({
                        String__Utf8Value::ctor(
                            t_1.p(),
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform,
                            ),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"JSON.stringify('\\uD800')".as_ptr(),
                            ),
                        );
                        t_1.live()
                    }),
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\\\"\\\\ud800\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uD800')\")))");
        let json = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"\"\\ud800\"".as_ptr(),
        );
        let parsed = MaybeLocal::<Value>::ToLocalChecked(&mut JSON::Parse(
            context,
            json,
            __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&MaybeLocal::<
                    crate::include::v8_primitive::String_,
                >::ToLocalChecked(
                    &mut JSON::Stringify(context, parsed, Local::<crate::include::v8_primitive::String_>::new())
                )) as *const Value,
                context,
                Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(json)
            )),
            V8_Fatal,
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DAAA
        let _cmp: bool = {
            rt::temp!(t_2, String__Utf8Value);
            base_CmpEQImpl_T_T_424_52daf(
                0,
                strcmp(
                    c"\"\\udaaa\"".as_ptr(),
                    String__Utf8Value::op_deref({
                        String__Utf8Value::ctor(
                            t_2.p(),
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform,
                            ),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"JSON.stringify('\\uDAAA')".as_ptr(),
                            ),
                        );
                        t_2.live()
                    }),
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\\\"\\\\udaaa\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDAAA')\")))");
        let json = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"\"\\udaaa\"".as_ptr(),
        );
        let parsed = MaybeLocal::<Value>::ToLocalChecked(&mut JSON::Parse(
            context,
            json,
            __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&MaybeLocal::<
                    crate::include::v8_primitive::String_,
                >::ToLocalChecked(
                    &mut JSON::Stringify(context, parsed, Local::<crate::include::v8_primitive::String_>::new())
                )) as *const Value,
                context,
                Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(json)
            )),
            V8_Fatal,
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DBFF
        let _cmp: bool = {
            rt::temp!(t_3, String__Utf8Value);
            base_CmpEQImpl_T_T_424_52daf(
                0,
                strcmp(
                    c"\"\\udbff\"".as_ptr(),
                    String__Utf8Value::op_deref({
                        String__Utf8Value::ctor(
                            t_3.p(),
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform,
                            ),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"JSON.stringify('\\uDBFF')".as_ptr(),
                            ),
                        );
                        t_3.live()
                    }),
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\\\"\\\\udbff\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDBFF')\")))");
        let json = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"\"\\udbff\"".as_ptr(),
        );
        let parsed = MaybeLocal::<Value>::ToLocalChecked(&mut JSON::Parse(
            context,
            json,
            __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&MaybeLocal::<
                    crate::include::v8_primitive::String_,
                >::ToLocalChecked(
                    &mut JSON::Stringify(context, parsed, Local::<crate::include::v8_primitive::String_>::new())
                )) as *const Value,
                context,
                Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(json)
            )),
            V8_Fatal,
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // Test some trailing surrogates (U+DC00 to U+DFFF).
        // U+DC00
        let _cmp: bool = {
            rt::temp!(t_4, String__Utf8Value);
            base_CmpEQImpl_T_T_424_52daf(
                0,
                strcmp(
                    c"\"\\udc00\"".as_ptr(),
                    String__Utf8Value::op_deref({
                        String__Utf8Value::ctor(
                            t_4.p(),
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform,
                            ),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"JSON.stringify('\\uDC00')".as_ptr(),
                            ),
                        );
                        t_4.live()
                    }),
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\\\"\\\\udc00\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDC00')\")))");
        let json = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"\"\\udc00\"".as_ptr(),
        );
        let parsed = MaybeLocal::<Value>::ToLocalChecked(&mut JSON::Parse(
            context,
            json,
            __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&MaybeLocal::<
                    crate::include::v8_primitive::String_,
                >::ToLocalChecked(
                    &mut JSON::Stringify(context, parsed, Local::<crate::include::v8_primitive::String_>::new())
                )) as *const Value,
                context,
                Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(json)
            )),
            V8_Fatal,
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DDDD
        let _cmp: bool = {
            rt::temp!(t_5, String__Utf8Value);
            base_CmpEQImpl_T_T_424_52daf(
                0,
                strcmp(
                    c"\"\\udddd\"".as_ptr(),
                    String__Utf8Value::op_deref({
                        String__Utf8Value::ctor(
                            t_5.p(),
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform,
                            ),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"JSON.stringify('\\uDDDD')".as_ptr(),
                            ),
                        );
                        t_5.live()
                    }),
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\\\"\\\\udddd\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDDDD')\")))");
        let json = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"\"\\udddd\"".as_ptr(),
        );
        let parsed = MaybeLocal::<Value>::ToLocalChecked(&mut JSON::Parse(
            context,
            json,
            __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&MaybeLocal::<
                    crate::include::v8_primitive::String_,
                >::ToLocalChecked(
                    &mut JSON::Stringify(context, parsed, Local::<crate::include::v8_primitive::String_>::new())
                )) as *const Value,
                context,
                Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(json)
            )),
            V8_Fatal,
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DFFF
        let _cmp: bool = {
            rt::temp!(t_6, String__Utf8Value);
            base_CmpEQImpl_T_T_424_52daf(
                0,
                strcmp(
                    c"\"\\udfff\"".as_ptr(),
                    String__Utf8Value::op_deref({
                        String__Utf8Value::ctor(
                            t_6.p(),
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform,
                            ),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                c"JSON.stringify('\\uDFFF')".as_ptr(),
                            ),
                        );
                        t_6.live()
                    }),
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\\\"\\\\udfff\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDFFF')\")))");
        let json = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"\"\\udfff\"".as_ptr(),
        );
        let parsed = MaybeLocal::<Value>::ToLocalChecked(&mut JSON::Parse(
            context,
            json,
            __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&MaybeLocal::<
                    crate::include::v8_primitive::String_,
                >::ToLocalChecked(
                    &mut JSON::Stringify(context, parsed, Local::<crate::include::v8_primitive::String_>::new())
                )) as *const Value,
                context,
                Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(json)
            )),
            V8_Fatal,
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
    }
}

pub static StringsTest_JSONStringifyWellFormed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_JSONStringifyWellFormed_Test_test_info_() {
    *StringsTest_JSONStringifyWellFormed_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_518d);
            string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"JSONStringifyWellFormed".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1180,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1180,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1180,
                ),
                unique_ptr_518d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_JSONStringifyWellFormed_Test>>(
                        TestFactoryImpl::<StringsTest_JSONStringifyWellFormed_Test>::internal_new_9d341(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StringsTest_JSONStringifyWellFormed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_CachedHashOverflow_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_CachedHashOverflow_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_CachedHashOverflow_Test),
    pub delete: unsafe fn(*mut StringsTest_CachedHashOverflow_Test),
    pub SetUp: unsafe fn(*mut StringsTest_CachedHashOverflow_Test),
    pub TearDown: unsafe fn(*mut StringsTest_CachedHashOverflow_Test),
    pub TestBody: unsafe fn(*mut StringsTest_CachedHashOverflow_Test),
    pub Setup: unsafe fn(*mut StringsTest_CachedHashOverflow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_CachedHashOverflow_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_CachedHashOverflow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_CachedHashOverflow_Test_vtable {
        destroy: StringsTest_CachedHashOverflow_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_CachedHashOverflow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_CachedHashOverflow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_CachedHashOverflow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_CachedHashOverflow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We incorrectly allowed strings to be tagged as array indices even if their
        // values didn't fit in the hash field.
        // See http://code.google.com/p/v8/issues/detail?id=728
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        // Lines must be executed sequentially. Combining them into one script
        // makes the bug go away.
        let mut lines: [*const i8; 7] = [
            c"var x = [];".as_ptr(),
            c"x[4] = 42;".as_ptr(),
            c"var s = \"1073741828\";".as_ptr(),
            c"x[s];".as_ptr(),
            c"x[s] = 37;".as_ptr(),
            c"x[4];".as_ptr(),
            c"x[s];".as_ptr(),
        ];
        let fortytwo = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(42), isolate);
        let thirtyseven = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(37), isolate);
        let mut results: [Handle<crate::src::objects::objects::Object>; 7] = [
            Handle::<crate::src::objects::objects::Object>::new_T_172::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ),
            ),
            Handle::<crate::src::objects::objects::Object>::new_T_172::<Smi>(fortytwo),
            Handle::<crate::src::objects::objects::Object>::new_T_172::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ),
            ),
            Handle::<crate::src::objects::objects::Object>::new_T_172::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ),
            ),
            Handle::<crate::src::objects::objects::Object>::new_T_172::<Smi>(thirtyseven),
            Handle::<crate::src::objects::objects::Object>::new_T_172::<Smi>(fortytwo),
            Handle::<crate::src::objects::objects::Object>::new_T_172::<Smi>(
                /* Bug yielded 42 here. */ thirtyseven,
            ),
        ];
        let context =
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>);
        let mut i: usize = 0;
        while i < rt::len(&raw const lines) {
            let line = *(&raw mut lines as *mut *const i8).add(i);
            rt::printf(c"%s\n".as_ptr(), rt::va!(line));
            let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                    context,
                    MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                        &mut crate::include::v8_primitive::String_::NewFromUtf8(
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform,
                            ),
                            line,
                            new_string_type::kNormal,
                            -1,
                        ),
                    ),
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                context,
            ));
            let _cmp = CmpEQImpl_bool_bool(
                IsUndefined(
                    (*(&raw mut results as *mut Handle<crate::src::objects::objects::Object>).add(i))
                        .internal_op_deref_const_2e33d(),
                ),
                Value::IsUndefined(Local::<Value>::op_arrow(&raw const result)),
            );
            rt::check!(_cmp, V8_Fatal, c"IsUndefined(*results[i]) == result->IsUndefined()");
            let _cmp = CmpEQImpl_bool_bool(
                IsNumber(
                    (*(&raw mut results as *mut Handle<crate::src::objects::objects::Object>).add(i))
                        .internal_op_deref_const_2e33d(),
                ),
                Value::IsNumber(Local::<Value>::op_arrow(&raw const result)),
            );
            rt::check!(_cmp, V8_Fatal, c"IsNumber(*results[i]) == result->IsNumber()");
            if Value::IsNumber(Local::<Value>::op_arrow(&raw const result)) {
                let mut value: i32 = 0;
                rt::check!(
                    crate::src::objects::objects::Object::ToInt32(
                        (*(&raw mut results as *mut Handle<crate::src::objects::objects::Object>).add(i))
                            .internal_op_deref_const_2e33d(),
                        &raw mut value
                    ),
                    V8_Fatal,
                    c"Object::ToInt32(*results[i], &value)"
                );
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    value,
                    Int32::Value(Local::<Int32>::op_arrow(&MaybeLocal::<Int32>::ToLocalChecked(&mut Value::ToInt32(
                        Local::<Value>::op_arrow(&raw const result),
                        context,
                    )))),
                );
                rt::check!(_cmp, V8_Fatal, c"value == result->ToInt32(context).ToLocalChecked()->Value()");
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static StringsTest_CachedHashOverflow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_CachedHashOverflow_Test_test_info_() {
    *StringsTest_CachedHashOverflow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_bf47_bbf47);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CachedHashOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1265,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1265,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1265,
            ),
            __Cr_unique_ptr_bf47_bbf47::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StringsTest_CachedHashOverflow_Test>>(TestFactoryImpl::<
                        StringsTest_CachedHashOverflow_Test,
                    >::internal_new_5ccbd(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_CachedHashOverflow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_SliceFromCons_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_SliceFromCons_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_SliceFromCons_Test),
    pub delete: unsafe fn(*mut StringsTest_SliceFromCons_Test),
    pub SetUp: unsafe fn(*mut StringsTest_SliceFromCons_Test),
    pub TearDown: unsafe fn(*mut StringsTest_SliceFromCons_Test),
    pub TestBody: unsafe fn(*mut StringsTest_SliceFromCons_Test),
    pub Setup: unsafe fn(*mut StringsTest_SliceFromCons_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_SliceFromCons_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_SliceFromCons_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_SliceFromCons_Test_vtable {
            destroy: StringsTest_SliceFromCons_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_SliceFromCons_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_SliceFromCons_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_SliceFromCons_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_SliceFromCons_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !FlagValues::string_slices.to_bool() {
            return;
        }
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let string = Factory::NewStringFromStaticChars::<19>(
            factory,
            c"parentparentparent".as_ptr() as *const [i8; 19],
            allocation_type::kYoung,
        );
        let parent = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, string, string, allocation_type::kYoung).ToHandleChecked();
        rt::check!(IsConsString(parent.internal_op_deref_const_a21ff().base), V8_Fatal, c"IsConsString(*parent)");
        rt::check!(!String_::IsFlat(parent.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"!parent->IsFlat()");
        let slice = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewSubString_String__Handle(
            factory, parent, 1, 25,
        ));
        // After slicing, the original string becomes a flat cons.
        rt::check!(String_::IsFlat(parent.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"parent->IsFlat()");
        rt::check!(
            IsSlicedString_Tagged_HeapObject(slice.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsSlicedString(*slice)"
        );
        // TODO(leszeks): Remove Tagged cast when .first() returns a Tagged.
        // Parent could have been short-circuited.
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<String_, String_>(
            SlicedString::parent(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                    slice.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            if IsConsString(parent.internal_op_deref_const_a21ff().base) {
                ConsString::first(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                        parent.internal_op_deref_const_a21ff(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            } else {
                parent.internal_op_deref_const_a21ff()
            },
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<SlicedString>(*slice)->parent() == IsConsString(*parent) ? Tagged(Cast<ConsString>(*parent)->first()) : *parent");
        rt::check!(
            IsSeqString_Tagged_HeapObject(
                SlicedString::parent(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                        slice.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug()
                    )
                    .op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsSeqString(Cast<SlicedString>(*slice)->parent())"
        );
        rt::check!(
            String_::IsFlat(slice.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"slice->IsFlat()"
        );
    }
}

pub static StringsTest_SliceFromCons_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_SliceFromCons_Test_test_info_() {
    *StringsTest_SliceFromCons_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0f5);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SliceFromCons".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1311,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1311,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1311,
            ),
            unique_ptr_e0f5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_SliceFromCons_Test>>(TestFactoryImpl::<
                    StringsTest_SliceFromCons_Test,
                >::internal_new_7d0a8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_SliceFromCons_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: base_Vector_d161b<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResource_vtable {
    pub destroy: unsafe fn(*mut OneByteVectorResource),
    pub delete: unsafe fn(*mut OneByteVectorResource),
    pub IsCacheable: unsafe fn(*const OneByteVectorResource) -> bool,
    pub Unaccount: unsafe fn(*mut OneByteVectorResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const OneByteVectorResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const OneByteVectorResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut OneByteVectorResource),
    pub Lock: unsafe fn(*const OneByteVectorResource),
    pub Unlock: unsafe fn(*const OneByteVectorResource),
    pub data: unsafe fn(*const OneByteVectorResource) -> *const i8,
    pub length: unsafe fn(*const OneByteVectorResource) -> usize,
}

pub static OneByteVectorResource_VTABLE: rt::Const<(rt::VTable<OneByteVectorResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OneByteVectorResource_vtable {
            destroy: OneByteVectorResource::dtor,
            delete: |p0| unsafe {
                OneByteVectorResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: OneByteVectorResource::data,
            length: OneByteVectorResource::length,
        },
    },));

impl OneByteVectorResource {
    #[inline]
    pub unsafe fn new(vector: base_Vector_d161b<i8>) -> Self {
        let mut this = Self { base: String__ExternalOneByteStringResource::new(), data_: vector };
        this.base.base.vptr = &raw const OneByteVectorResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).data_.length() as usize }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_.begin() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternal_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternal_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_InternalizeExternal_Test),
    pub delete: unsafe fn(*mut StringsTest_InternalizeExternal_Test),
    pub SetUp: unsafe fn(*mut StringsTest_InternalizeExternal_Test),
    pub TearDown: unsafe fn(*mut StringsTest_InternalizeExternal_Test),
    pub TestBody: unsafe fn(*mut StringsTest_InternalizeExternal_Test),
    pub Setup: unsafe fn(*mut StringsTest_InternalizeExternal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_InternalizeExternal_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_InternalizeExternal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_InternalizeExternal_Test_vtable {
        destroy: StringsTest_InternalizeExternal_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_InternalizeExternal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_InternalizeExternal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_InternalizeExternal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_InternalizeExternal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(stress_incremental_marking, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            stress_incremental_marking,
            &raw mut (*v8_flags.p()).stress_incremental_marking,
            false,
        );
        let _stress_incremental_marking = rt::guard(stress_incremental_marking);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = crate::src::execution::isolate::Isolate::factory(isolate);
        // This won't leak; the external string mechanism will call Dispose() on it.
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteVectorResource>()) as *mut OneByteVectorResource,
            OneByteVectorResource::new(base_Vector_d161b::<i8>::new_T_usize(c"prop-1234".as_ptr(), 9)),
        );
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_TestWithPlatform,
            )));
            let ext_string = MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewExternalOneByte(
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                    resource as *mut String__ExternalOneByteStringResource,
                ),
            );
            let string = Utils::OpenHandle_String__ptr(
                Local::<crate::include::v8_primitive::String_>::op_deref(&raw const ext_string),
                false,
            );
            rt::check!(
                IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"IsExternalString(*string)"
            );
            rt::check!(
                !IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"!IsInternalizedString(*string)"
            );
            rt::check!(
                !HeapLayout::InYoungGeneration_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"!i::HeapLayout::InYoungGeneration(*string)"
            );
            crate::src::execution::isolate::Isolate::string_table(isolate);
            let _cmp = CmpEQImpl_usize_usize(
                StringTable::TryStringToIndexOrLookupExisting(
                    isolate,
                    HeapObject::ptr(string.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                ),
                Smi::FromInt(kNotFound).base.ptr(),
            );
            rt::check!(_cmp, V8_Fatal, c"isolate->string_table()->TryStringToIndexOrLookupExisting( isolate, string->ptr()) == Smi::FromInt(ResultSentinel::kNotFound).ptr()");
            Factory::InternalizeName_String_(factory, string);
            rt::check!(
                IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"IsExternalString(*string)"
            );
            rt::check!(
                IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"IsInternalizedString(*string)"
            );
            rt::check!(
                !HeapLayout::InYoungGeneration_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"!i::HeapLayout::InYoungGeneration(*string)"
            );
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

pub static StringsTest_InternalizeExternal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_InternalizeExternal_Test_test_info_() {
    *StringsTest_InternalizeExternal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_583c);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1347,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1347,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1347,
            ),
            unique_ptr_583c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StringsTest_InternalizeExternal_Test>>(TestFactoryImpl::<
                        StringsTest_InternalizeExternal_Test,
                    >::internal_new_d1ccb(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_InternalizeExternal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Regress1402187_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Regress1402187_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_Regress1402187_Test),
    pub delete: unsafe fn(*mut StringsTest_Regress1402187_Test),
    pub SetUp: unsafe fn(*mut StringsTest_Regress1402187_Test),
    pub TearDown: unsafe fn(*mut StringsTest_Regress1402187_Test),
    pub TestBody: unsafe fn(*mut StringsTest_Regress1402187_Test),
    pub Setup: unsafe fn(*mut StringsTest_Regress1402187_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_Regress1402187_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_Regress1402187_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_Regress1402187_Test_vtable {
            destroy: StringsTest_Regress1402187_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_Regress1402187_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_Regress1402187_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_Regress1402187_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_Regress1402187_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = crate::src::execution::isolate::Isolate::factory(isolate);
        // This won't leak; the external string mechanism will call Dispose() on it.
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteVectorResource>()) as *mut OneByteVectorResource,
            OneByteVectorResource::new(base_Vector_d161b::<i8>::new_T_usize(
                StringsTest_Regress1402187_Test_TestBody_ext_string_content.p() as *const i8,
                19,
            )),
        );
        let fake_hash = Name::CreateHashFieldValue(4711, name_hash_field_type::kHash);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_TestWithPlatform,
            )));
            // Internalize a string with the same hash to ensure collision.
            let intern = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"internalized1234567".as_ptr(),
                allocation_type::kOld,
            );
            Name::set_raw_hash_field(intern.internal_op_arrow_const_e867b().op_arrow() as *mut Name, fake_hash);
            Factory::InternalizeName_String_(factory, intern);
            rt::check!(
                IsInternalizedString_Tagged_HeapObject(intern.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"IsInternalizedString(*intern)"
            );
            let ext_string = Utils::ToLocal_Handle_String_(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    factory as *mut FactoryBase<Factory>,
                    StringsTest_Regress1402187_Test_TestBody_ext_string_content.p() as *const i8,
                    allocation_type::kOld,
                ),
            );
            rt::check!(
                crate::include::v8_primitive::String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
                    Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const ext_string),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                    resource as *mut String__ExternalOneByteStringResource
                ),
                V8_Fatal,
                c"ext_string->MakeExternal(v8_isolate(), resource)"
            );
            let mut string = Utils::OpenHandle_String__ptr(
                Local::<crate::include::v8_primitive::String_>::op_deref(&raw const ext_string),
                false,
            );
            Name::set_raw_hash_field(string.internal_op_arrow_const_e867b().op_arrow() as *mut Name, fake_hash);
            rt::check!(
                IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"IsExternalString(*string)"
            );
            rt::check!(
                !StringShape::new_Tagged_String_(string.internal_op_deref_const_a21ff()).IsUncachedExternal(),
                V8_Fatal,
                c"!StringShape(*string).IsUncachedExternal()"
            );
            rt::check!(
                !IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"!IsInternalizedString(*string)"
            );
            rt::check!(
                !String_::Equals_Isolate_ptr(
                    isolate,
                    DirectHandle::<String_>::internal_new_T_674_f08ef(string),
                    DirectHandle::<String_>::internal_new_T_674_f08ef(intern)
                ),
                V8_Fatal,
                c"!String::Equals(isolate, string, intern)"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Name::hash(string.internal_op_arrow_const_e867b().op_arrow() as *const Name),
                Name::hash(intern.internal_op_arrow_const_e867b().op_arrow() as *const Name),
            );
            rt::check!(_cmp, V8_Fatal, c"string->hash() == intern->hash()");
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                String_::length(string.internal_op_arrow_const_e867b().op_arrow()),
                String_::length(intern.internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"string->length() == intern->length()");
            crate::src::execution::isolate::Isolate::string_table(isolate);
            let _cmp = CmpEQImpl_usize_usize(
                StringTable::TryStringToIndexOrLookupExisting(
                    isolate,
                    HeapObject::ptr(string.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                ),
                Smi::FromInt(kNotFound).base.ptr(),
            );
            rt::check!(_cmp, V8_Fatal, c"isolate->string_table()->TryStringToIndexOrLookupExisting( isolate, string->ptr()) == Smi::FromInt(ResultSentinel::kNotFound).ptr()");
            string = Factory::InternalizeString_String_(factory, string);
            rt::check!(
                IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"IsExternalString(*string)"
            );
            rt::check!(
                IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"IsInternalizedString(*string)"
            );
        }
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
    }
}

pub static StringsTest_Regress1402187_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_Regress1402187_Test_test_info_() {
    *StringsTest_Regress1402187_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7bf);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress1402187".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1376,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1376,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1376,
            ),
            unique_ptr_f7bf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_Regress1402187_Test>>(TestFactoryImpl::<
                    StringsTest_Regress1402187_Test,
                >::internal_new_a165d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_Regress1402187_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// This won't leak; the external string mechanism will call Dispose() on it.
pub static StringsTest_Regress1402187_Test_TestBody_ext_string_content: rt::Const<[i8; 20]> =
    rt::Const::new(rt::chars(b"prop-1234567890asdf"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_SliceFromExternal_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_SliceFromExternal_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_SliceFromExternal_Test),
    pub delete: unsafe fn(*mut StringsTest_SliceFromExternal_Test),
    pub SetUp: unsafe fn(*mut StringsTest_SliceFromExternal_Test),
    pub TearDown: unsafe fn(*mut StringsTest_SliceFromExternal_Test),
    pub TestBody: unsafe fn(*mut StringsTest_SliceFromExternal_Test),
    pub Setup: unsafe fn(*mut StringsTest_SliceFromExternal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_SliceFromExternal_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_SliceFromExternal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_SliceFromExternal_Test_vtable {
        destroy: StringsTest_SliceFromExternal_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_SliceFromExternal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_SliceFromExternal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_SliceFromExternal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_SliceFromExternal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !FlagValues::string_slices.to_bool() {
            return;
        }
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let mut resource = OneByteVectorResource::new(base_Vector_d161b::<i8>::new_T_usize(
            c"abcdefghijklmnopqrstuvwxyz".as_ptr(),
            26,
        ));
        let string = Factory::NewExternalStringFromOneByte(
            factory,
            &raw mut resource as *mut String__ExternalOneByteStringResource,
        )
        .ToHandleChecked();
        rt::check!(
            IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsExternalString(*string)"
        );
        let slice = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewSubString_String__Handle(
            factory, string, 1, 25,
        ));
        rt::check!(
            IsSlicedString_Tagged_HeapObject(slice.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsSlicedString(*slice)"
        );
        rt::check!(
            IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsExternalString(*string)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<String_, String_>(
            SlicedString::parent(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                    slice.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            string.internal_op_deref_const_a21ff(),
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<SlicedString>(*slice)->parent() == *string");
        rt::check!(
            IsExternalString_Tagged_HeapObject(
                SlicedString::parent(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                        slice.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug()
                    )
                    .op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsExternalString(Cast<SlicedString>(*slice)->parent())"
        );
        rt::check!(
            String_::IsFlat(slice.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"slice->IsFlat()"
        );
        // This avoids the GC from trying to free stack allocated resources.
        ExternalString::ReleaseResourceForTesting(
            internal_Cast_T_SourceLocation_520_d4b93::<String_, ExternalString>(
                string,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_arrow_const_e867b()
            .op_arrow(),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
    }
}

pub static StringsTest_SliceFromExternal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_SliceFromExternal_Test_test_info_() {
    *StringsTest_SliceFromExternal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_65b4);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SliceFromExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1419,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1419,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1419,
            ),
            unique_ptr_65b4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_SliceFromExternal_Test>>(TestFactoryImpl::<
                    StringsTest_SliceFromExternal_Test,
                >::internal_new_6cb93(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_SliceFromExternal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn ExternalizeDuringJsonStringifyCallback(args: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(args);
    let context = Isolate::GetCurrentContext(isolate);
    let key = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            context,
            crate::include::v8_primitive::String_::NewFromUtf8Literal_i8_array_ref::<2, 2>(
                isolate,
                c"p".as_ptr() as *const [i8; 2],
                new_string_type::kNormal,
            ),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        context,
    ));
    let resource = rt::new_at(
        rt::operator_new(size_of::<OneByteVectorResource>()) as *mut OneByteVectorResource,
        OneByteVectorResource::new(base_Vector_d161b::<i8>::new_T_usize(
            ExternalizeDuringJsonStringifyCallback_ext_string_content.p() as *const i8,
            19,
        )),
    );
    rt::check!(
        crate::include::v8_primitive::String_::MakeExternal_Isolate_ptr_ExternalOneByteStringResource_ptr(
            crate::include::v8_primitive::String_::Cast(Local::<Value>::op_deref(&raw const key) as *mut Data),
            isolate,
            resource as *mut String__ExternalOneByteStringResource
        ),
        V8_Fatal,
        c"v8::String::Cast(*key)->MakeExternal(isolate, resource)"
    );
}

pub static ExternalizeDuringJsonStringifyCallback_ext_string_content: rt::Const<[i8; 20]> =
    rt::Const::new(rt::chars(b"prop-1234567890asdf"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ExternalizeDuringJsonStringify_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ExternalizeDuringJsonStringify_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_ExternalizeDuringJsonStringify_Test),
    pub delete: unsafe fn(*mut StringsTest_ExternalizeDuringJsonStringify_Test),
    pub SetUp: unsafe fn(*mut StringsTest_ExternalizeDuringJsonStringify_Test),
    pub TearDown: unsafe fn(*mut StringsTest_ExternalizeDuringJsonStringify_Test),
    pub TestBody: unsafe fn(*mut StringsTest_ExternalizeDuringJsonStringify_Test),
    pub Setup:
        unsafe fn(*mut StringsTest_ExternalizeDuringJsonStringify_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_ExternalizeDuringJsonStringify_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_ExternalizeDuringJsonStringify_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_ExternalizeDuringJsonStringify_Test_vtable {
        destroy: StringsTest_ExternalizeDuringJsonStringify_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_ExternalizeDuringJsonStringify_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_ExternalizeDuringJsonStringify_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_ExternalizeDuringJsonStringify_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_ExternalizeDuringJsonStringify_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let global = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            isolate,
            c"callExternal".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(ExternalizeDuringJsonStringifyCallback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        let local_context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, local_context);
        let _context_scope = rt::guard(context_scope);
        let stringified = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS_Local_Context_i8_ptr(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            local_context,
            StringsTest_ExternalizeDuringJsonStringify_Test_TestBody_script.p() as *const i8,
        );
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(Local::<crate::include::v8_primitive::String_>::op_arrow(&crate::include::v8_primitive::String_::NewFromUtf8Literal_i8_array_ref::<59, 59>(isolate, c"[{\"prop-1234567890asdf\":3},null,{\"prop-1234567890asdf\":4}]".as_ptr() as *const [i8; 59], new_string_type::kNormal)) as *const Value, local_context, stringified)), V8_Fatal, c"v8::String::NewFromUtf8Literal( isolate, R\"([{\"prop-1234567890asdf\":3},null,{\"prop-1234567890asdf\":4}])\") ->Equals(local_context, stringified) .FromJust()");
    }
}

pub static StringsTest_ExternalizeDuringJsonStringify_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_ExternalizeDuringJsonStringify_Test_test_info_() {
    *StringsTest_ExternalizeDuringJsonStringify_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d7d);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExternalizeDuringJsonStringify".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1454,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1454,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1454,
            ),
            unique_ptr_4d7d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_ExternalizeDuringJsonStringify_Test>>(
                    TestFactoryImpl::<StringsTest_ExternalizeDuringJsonStringify_Test>::internal_new_3eb23(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_ExternalizeDuringJsonStringify_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static StringsTest_ExternalizeDuringJsonStringify_Test_TestBody_script: rt::Const<[i8; 136]> = rt::Const::new(rt::chars(b"\n    var p = \"prop-1234567890asdf\";\n    JSON.stringify([\n      { [p]: 3 },\n      { toJSON: callExternal },\n      { [p]: 4 },\n    ]);\n  "));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_TrivialSlice_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_TrivialSlice_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_TrivialSlice_Test),
    pub delete: unsafe fn(*mut StringsTest_TrivialSlice_Test),
    pub SetUp: unsafe fn(*mut StringsTest_TrivialSlice_Test),
    pub TearDown: unsafe fn(*mut StringsTest_TrivialSlice_Test),
    pub TestBody: unsafe fn(*mut StringsTest_TrivialSlice_Test),
    pub Setup: unsafe fn(*mut StringsTest_TrivialSlice_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_TrivialSlice_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_TrivialSlice_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_TrivialSlice_Test_vtable {
            destroy: StringsTest_TrivialSlice_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_TrivialSlice_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_TrivialSlice_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_TrivialSlice_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_TrivialSlice_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This tests whether a slice that contains the entire parent string
        // actually creates a new string (it should not).
        if !FlagValues::string_slices.to_bool() {
            return;
        }
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let init: *const i8 = c"var str = 'abcdefghijklmnopqrstuvwxyz';".as_ptr();
        let check: *const i8 = c"str.slice(0,26)".as_ptr();
        let crosscheck: *const i8 = c"str.slice(1,25)".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            init,
        );
        let mut result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            check,
        );
        rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
        let mut string = Utils::OpenHandle_String__ptr(
            crate::include::v8_primitive::String_::Cast(Local::<Value>::op_deref(&raw const result) as *mut Data),
            false,
        );
        rt::check!(
            !IsSlicedString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"!IsSlicedString(*string)"
        );
        string = Factory::NewSubString_String__Handle(factory, string, 0, 26);
        rt::check!(
            !IsSlicedString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"!IsSlicedString(*string)"
        );
        result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            crosscheck,
        );
        rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
        string = Utils::OpenHandle_String__ptr(
            crate::include::v8_primitive::String_::Cast(Local::<Value>::op_deref(&raw const result) as *mut Data),
            false,
        );
        rt::check!(
            IsSlicedString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsSlicedString(*string)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp(
                c"bcdefghijklmnopqrstuvwxy".as_ptr(),
                rt::scoped(String_::ToCString(
                    string.internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"bcdefghijklmnopqrstuvwxy\", string->ToCString().get())");
    }
}

pub static StringsTest_TrivialSlice_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_TrivialSlice_Test_test_info_() {
    *StringsTest_TrivialSlice_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eea4);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrivialSlice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1480,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1480,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1480,
            ),
            unique_ptr_eea4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_TrivialSlice_Test>>(TestFactoryImpl::<
                    StringsTest_TrivialSlice_Test,
                >::internal_new_e956f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_TrivialSlice_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_SliceFromSlice_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_SliceFromSlice_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_SliceFromSlice_Test),
    pub delete: unsafe fn(*mut StringsTest_SliceFromSlice_Test),
    pub SetUp: unsafe fn(*mut StringsTest_SliceFromSlice_Test),
    pub TearDown: unsafe fn(*mut StringsTest_SliceFromSlice_Test),
    pub TestBody: unsafe fn(*mut StringsTest_SliceFromSlice_Test),
    pub Setup: unsafe fn(*mut StringsTest_SliceFromSlice_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_SliceFromSlice_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_SliceFromSlice_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_SliceFromSlice_Test_vtable {
            destroy: StringsTest_SliceFromSlice_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_SliceFromSlice_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_SliceFromSlice_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_SliceFromSlice_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_SliceFromSlice_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This tests whether a slice that contains the entire parent string
        // actually creates a new string (it should not).
        if !FlagValues::string_slices.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let init: *const i8 = c"var str = 'abcdefghijklmnopqrstuvwxyz';".as_ptr();
        let slice: *const i8 = c"var slice = ''; slice = str.slice(1,-1); slice".as_ptr();
        let slice_from_slice: *const i8 = c"slice.slice(1,-1);".as_ptr();
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            init,
        );
        let mut result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            slice,
        );
        rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
        let mut string = Utils::OpenDirectHandle_String__ptr(
            crate::include::v8_primitive::String_::Cast(Local::<Value>::op_deref(&raw const result) as *mut Data),
            false,
        );
        rt::check!(
            IsSlicedString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsSlicedString(*string)"
        );
        rt::check!(
            IsSeqString_Tagged_HeapObject(
                SlicedString::parent(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                        string.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug()
                    )
                    .op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsSeqString(Cast<SlicedString>(*string)->parent())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp(
                c"bcdefghijklmnopqrstuvwxy".as_ptr(),
                rt::scoped(String_::ToCString(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"bcdefghijklmnopqrstuvwxy\", string->ToCString().get())");
        result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            slice_from_slice,
        );
        rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
        string = Utils::OpenDirectHandle_String__ptr(
            crate::include::v8_primitive::String_::Cast(Local::<Value>::op_deref(&raw const result) as *mut Data),
            false,
        );
        rt::check!(
            IsSlicedString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsSlicedString(*string)"
        );
        rt::check!(
            IsSeqString_Tagged_HeapObject(
                SlicedString::parent(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                        string.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug()
                    )
                    .op_arrow()
                )
                .base
            ),
            V8_Fatal,
            c"IsSeqString(Cast<SlicedString>(*string)->parent())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            strcmp(
                c"cdefghijklmnopqrstuvwx".as_ptr(),
                rt::scoped(String_::ToCString(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"cdefghijklmnopqrstuvwx\", string->ToCString().get())");
    }
}

pub static StringsTest_SliceFromSlice_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_SliceFromSlice_Test_test_info_() {
    *StringsTest_SliceFromSlice_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f203);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SliceFromSlice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1508,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1508,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1508,
            ),
            unique_ptr_f203::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_SliceFromSlice_Test>>(TestFactoryImpl::<
                    StringsTest_SliceFromSlice_Test,
                >::internal_new_f8548(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_SliceFromSlice_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTest_OneByteArrayJoin_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTest_OneByteArrayJoin_Test_vtable {
    pub destroy: unsafe fn(*mut StringsUninitializedTest_OneByteArrayJoin_Test),
    pub delete: unsafe fn(*mut StringsUninitializedTest_OneByteArrayJoin_Test),
    pub SetUp: unsafe fn(*mut StringsUninitializedTest_OneByteArrayJoin_Test),
    pub TearDown: unsafe fn(*mut StringsUninitializedTest_OneByteArrayJoin_Test),
    pub TestBody: unsafe fn(*mut StringsUninitializedTest_OneByteArrayJoin_Test),
    pub Setup:
        unsafe fn(*mut StringsUninitializedTest_OneByteArrayJoin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsUninitializedTest_OneByteArrayJoin_Test_VTABLE: rt::Const<(
    rt::VTable<StringsUninitializedTest_OneByteArrayJoin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsUninitializedTest_OneByteArrayJoin_Test_vtable {
        destroy: StringsUninitializedTest_OneByteArrayJoin_Test::dtor,
        delete: |p0| unsafe {
            StringsUninitializedTest_OneByteArrayJoin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsUninitializedTest_OneByteArrayJoin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsUninitializedTest_OneByteArrayJoin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const StringsUninitializedTest_OneByteArrayJoin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        let _allocator = rt::guard(&raw mut allocator);
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        // Set heap limits.
        ResourceConstraints::set_max_young_generation_size_in_bytes(
            &raw mut (*create_params).constraints,
            (3 * MB) as usize,
        );
        ResourceConstraints::set_max_old_generation_size_in_bytes(
            &raw mut (*create_params).constraints,
            (7 * MB) as usize,
        );
        (*create_params).array_buffer_allocator = allocator.get();
        let isolate = Isolate::New(create_params);
        Isolate::Enter(isolate);
        {
            // String s is made of 2^17 = 131072 'c' characters and a is an array
            // starting with 'bad', followed by 2^14 times the string s. That means the
            // total length of the concatenated strings is 2^31 + 3. So on 32bit systems
            // summing the lengths of the strings (as Smis) overflows and wraps.
            let _scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(try_catch, isolate);
            let _try_catch = rt::guard(try_catch);
            rt::check!(TryRunJS(isolate, context, c"var two_14 = Math.pow(2, 14);var two_17 = Math.pow(2, 17);var s = Array(two_17 + 1).join('c');var a = ['bad'];for (var i = 1; i <= two_14; i++) a.push(s);a.join();".as_ptr()).IsEmpty(), V8_Fatal, c"TryRunJS(isolate, context, \"var two_14 = Math.pow(2, 14);\" \"var two_17 = Math.pow(2, 17);\" \"var s = Array(two_17 + 1).join('c');\" \"var a = ['bad'];\" \"for (var i = 1; i <= two_14; i++) a.push(s);\" \"a.join(\" \");\") .IsEmpty()");
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        }
        Isolate::Exit(isolate);
        Isolate::Dispose(isolate);
    }
}

pub static StringsUninitializedTest_OneByteArrayJoin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsUninitializedTest_OneByteArrayJoin_Test_test_info_() {
    *StringsUninitializedTest_OneByteArrayJoin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5043);
        string::ctor_0(t_1.p(), c"StringsUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneByteArrayJoin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1535,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1535,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1535,
            ),
            unique_ptr_5043::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsUninitializedTest_OneByteArrayJoin_Test>>(
                    TestFactoryImpl::<StringsUninitializedTest_OneByteArrayJoin_Test>::internal_new_5d0fd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsUninitializedTest_OneByteArrayJoin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

pub static global_use_counts: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn MockUseCounterCallback(isolate: *mut Isolate, feature: Isolate_UseCounterFeature) {
    let p_1 = (*global_use_counts.p()).offset(feature as isize);
    *p_1 = (*p_1).wrapping_add(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_CountBreakIterator_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_CountBreakIterator_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_CountBreakIterator_Test),
    pub delete: unsafe fn(*mut StringsTest_CountBreakIterator_Test),
    pub SetUp: unsafe fn(*mut StringsTest_CountBreakIterator_Test),
    pub TearDown: unsafe fn(*mut StringsTest_CountBreakIterator_Test),
    pub TestBody: unsafe fn(*mut StringsTest_CountBreakIterator_Test),
    pub Setup: unsafe fn(*mut StringsTest_CountBreakIterator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_CountBreakIterator_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_CountBreakIterator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_CountBreakIterator_Test_vtable {
        destroy: StringsTest_CountBreakIterator_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_CountBreakIterator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_CountBreakIterator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_CountBreakIterator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_CountBreakIterator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
            [0; Isolate::kUseCounterFeatureCount as usize];
        *global_use_counts.p() = &raw mut use_counts as *mut i32;
        Isolate::SetUseCounterCallback(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            Some(MockUseCounterCallback),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[1]);
        rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kBreakIterator]");
        let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"(function() {  if (!this.Intl) return 0;  var iterator = Intl.v8BreakIterator(['en']);  iterator.adoptText('Now is the time');  iterator.next();  return iterator.next();})();".as_ptr());
        rt::check!(Value::IsNumber(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsNumber()");
        let uses: i32 =
            if Int32::Value(Local::<Int32>::op_arrow(&MaybeLocal::<Int32>::ToLocalChecked(&mut Value::ToInt32(
                Local::<Value>::op_arrow(&raw const result),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )))) == 0
            {
                0
            } else {
                1
            };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(uses, use_counts[1]);
        rt::check!(_cmp, V8_Fatal, c"uses == use_counts[v8::Isolate::kBreakIterator]");
        // Make sure GC cleans up the break iterator, so we don't get a memory leak
        // reported by ASAN.
        Isolate::LowMemoryNotification(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        ));
        *global_use_counts.p() = std::ptr::null_mut::<i32>();
    }
}

pub static StringsTest_CountBreakIterator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_CountBreakIterator_Test_test_info_() {
    *StringsTest_CountBreakIterator_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6111_a6111);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountBreakIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1584,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1584,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1584,
            ),
            __Cr_unique_ptr_6111_a6111::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StringsTest_CountBreakIterator_Test>>(TestFactoryImpl::<
                        StringsTest_CountBreakIterator_Test,
                    >::internal_new_ba542(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_CountBreakIterator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringReplaceAtomTwoByteResult_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringReplaceAtomTwoByteResult_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_StringReplaceAtomTwoByteResult_Test),
    pub delete: unsafe fn(*mut StringsTest_StringReplaceAtomTwoByteResult_Test),
    pub SetUp: unsafe fn(*mut StringsTest_StringReplaceAtomTwoByteResult_Test),
    pub TearDown: unsafe fn(*mut StringsTest_StringReplaceAtomTwoByteResult_Test),
    pub TestBody: unsafe fn(*mut StringsTest_StringReplaceAtomTwoByteResult_Test),
    pub Setup:
        unsafe fn(*mut StringsTest_StringReplaceAtomTwoByteResult_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_StringReplaceAtomTwoByteResult_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_StringReplaceAtomTwoByteResult_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_StringReplaceAtomTwoByteResult_Test_vtable {
        destroy: StringsTest_StringReplaceAtomTwoByteResult_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_StringReplaceAtomTwoByteResult_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_StringReplaceAtomTwoByteResult_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_StringReplaceAtomTwoByteResult_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_StringReplaceAtomTwoByteResult_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var subject = 'one_byte~only~string~'; var replace = '\x80';            subject.replace(/~/g, replace);  ".as_ptr());
        rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
        let string = Utils::OpenDirectHandle_String__ptr(
            crate::include::v8_primitive::String_::Cast(Local::<Value>::op_deref(&raw const result) as *mut Data),
            false,
        );
        rt::check!(
            String_::IsTwoByteRepresentation(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"string->IsTwoByteRepresentation()"
        );
        let expected = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"one_byte\x80only\x80string\x80".as_ptr(),
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const expected) as *const Value,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                result
            )),
            V8_Fatal,
            c"expected->Equals(v8_context(), result).FromJust()"
        );
    }
}

pub static StringsTest_StringReplaceAtomTwoByteResult_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_StringReplaceAtomTwoByteResult_Test_test_info_() {
    *StringsTest_StringReplaceAtomTwoByteResult_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cf70);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringReplaceAtomTwoByteResult".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1608,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1608,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1608,
            ),
            unique_ptr_cf70::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_StringReplaceAtomTwoByteResult_Test>>(
                    TestFactoryImpl::<StringsTest_StringReplaceAtomTwoByteResult_Test>::internal_new_6bbc9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_StringReplaceAtomTwoByteResult_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_IsAscii_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_IsAscii_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_IsAscii_Test),
    pub delete: unsafe fn(*mut StringsTest_IsAscii_Test),
    pub SetUp: unsafe fn(*mut StringsTest_IsAscii_Test),
    pub TearDown: unsafe fn(*mut StringsTest_IsAscii_Test),
    pub TestBody: unsafe fn(*mut StringsTest_IsAscii_Test),
    pub Setup: unsafe fn(*mut StringsTest_IsAscii_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_IsAscii_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_IsAscii_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_IsAscii_Test_vtable {
            destroy: StringsTest_IsAscii_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_IsAscii_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_IsAscii_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_IsAscii_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const StringsTest_IsAscii_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(
            String_::IsAscii(std::ptr::null::<i8>(), 0),
            V8_Fatal,
            c"String::IsAscii(static_cast<char*>(nullptr), 0)"
        );
        rt::check!(
            String_::IsOneByte(std::ptr::null::<u16>(), 0),
            V8_Fatal,
            c"String::IsOneByte(static_cast<base::uc16*>(nullptr), 0)"
        );
    }
}

pub static StringsTest_IsAscii_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_IsAscii_Test_test_info_() {
    *StringsTest_IsAscii_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c1d);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsAscii".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1623,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1623,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1623,
            ),
            unique_ptr_2c1d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_IsAscii_Test>>(TestFactoryImpl::<
                    StringsTest_IsAscii_Test,
                >::internal_new_fe7fe(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_IsAscii_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyResource {
    pub base: String__ExternalStringResource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyResource_vtable {
    pub destroy: unsafe fn(*mut DummyResource),
    pub delete: unsafe fn(*mut DummyResource),
    pub IsCacheable: unsafe fn(*const DummyResource) -> bool,
    pub Unaccount: unsafe fn(*mut DummyResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const DummyResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const DummyResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut DummyResource),
    pub Lock: unsafe fn(*const DummyResource),
    pub Unlock: unsafe fn(*const DummyResource),
    pub data: unsafe fn(*const DummyResource) -> *const u16,
    pub length: unsafe fn(*const DummyResource) -> usize,
}

pub static DummyResource_VTABLE: rt::Const<(rt::VTable<DummyResource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DummyResource_vtable {
        destroy: DummyResource::dtor,
        delete: |p0| unsafe {
            DummyResource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: |p0| unsafe {
            String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
        },
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: DummyResource::data,
        length: DummyResource::length,
    },
},));

impl DummyResource {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: String__ExternalStringResource::new() };
        this.base.base.vptr = &raw const DummyResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { std::ptr::null::<u16>() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (1i32 << 30) as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyOneByteResource {
    pub base: String__ExternalOneByteStringResource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyOneByteResource_vtable {
    pub destroy: unsafe fn(*mut DummyOneByteResource),
    pub delete: unsafe fn(*mut DummyOneByteResource),
    pub IsCacheable: unsafe fn(*const DummyOneByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut DummyOneByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const DummyOneByteResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const DummyOneByteResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut DummyOneByteResource),
    pub Lock: unsafe fn(*const DummyOneByteResource),
    pub Unlock: unsafe fn(*const DummyOneByteResource),
    pub data: unsafe fn(*const DummyOneByteResource) -> *const i8,
    pub length: unsafe fn(*const DummyOneByteResource) -> usize,
}

pub static DummyOneByteResource_VTABLE: rt::Const<(rt::VTable<DummyOneByteResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DummyOneByteResource_vtable {
            destroy: DummyOneByteResource::dtor,
            delete: |p0| unsafe {
                DummyOneByteResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: DummyOneByteResource::data,
            length: DummyOneByteResource::length,
        },
    },));

impl DummyOneByteResource {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: String__ExternalOneByteStringResource::new() };
        this.base.base.vptr = &raw const DummyOneByteResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { std::ptr::null::<i8>() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (1i32 << 30) as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InvalidExternalString_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InvalidExternalString_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_InvalidExternalString_Test),
    pub delete: unsafe fn(*mut StringsTest_InvalidExternalString_Test),
    pub SetUp: unsafe fn(*mut StringsTest_InvalidExternalString_Test),
    pub TearDown: unsafe fn(*mut StringsTest_InvalidExternalString_Test),
    pub TestBody: unsafe fn(*mut StringsTest_InvalidExternalString_Test),
    pub Setup: unsafe fn(*mut StringsTest_InvalidExternalString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_InvalidExternalString_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_InvalidExternalString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_InvalidExternalString_Test_vtable {
        destroy: StringsTest_InvalidExternalString_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_InvalidExternalString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_InvalidExternalString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_InvalidExternalString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_InvalidExternalString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        {
            let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let mut r = DummyOneByteResource::new();
            rt::check!(
                Factory::NewExternalStringFromOneByte(
                    crate::src::execution::isolate::Isolate::factory(isolate),
                    &raw mut r as *mut String__ExternalOneByteStringResource
                )
                .base
                .is_null(),
                V8_Fatal,
                c"isolate->factory()->NewExternalStringFromOneByte(&r).is_null()"
            );
            rt::check!(
                crate::src::execution::isolate::Isolate::has_exception(isolate),
                V8_Fatal,
                c"isolate->has_exception()"
            );
            crate::src::execution::isolate::Isolate::clear_exception(isolate);
        }
        {
            let _scope_2 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let mut r = DummyResource::new();
            rt::check!(
                Factory::NewExternalStringFromTwoByte(
                    crate::src::execution::isolate::Isolate::factory(isolate),
                    &raw mut r as *mut String__ExternalStringResource
                )
                .base
                .is_null(),
                V8_Fatal,
                c"isolate->factory()->NewExternalStringFromTwoByte(&r).is_null()"
            );
            rt::check!(
                crate::src::execution::isolate::Isolate::has_exception(isolate),
                V8_Fatal,
                c"isolate->has_exception()"
            );
            crate::src::execution::isolate::Isolate::clear_exception(isolate);
        }
    }
}

pub static StringsTest_InvalidExternalString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_InvalidExternalString_Test_test_info_() {
    *StringsTest_InvalidExternalString_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2c0e);
            string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"InvalidExternalString".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1709,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1709,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1709,
                ),
                unique_ptr_2c0e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_InvalidExternalString_Test>>(
                        TestFactoryImpl::<StringsTest_InvalidExternalString_Test>::internal_new_20cc6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StringsTest_InvalidExternalString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub const StringsTest_StringOOMNewStringFromUtf8_Test_TestBody_invalid: i32 = (String_::kMaxLength + 1) as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringOOMNewStringFromUtf8_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringOOMNewStringFromUtf8_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_StringOOMNewStringFromUtf8_Test),
    pub delete: unsafe fn(*mut StringsTest_StringOOMNewStringFromUtf8_Test),
    pub SetUp: unsafe fn(*mut StringsTest_StringOOMNewStringFromUtf8_Test),
    pub TearDown: unsafe fn(*mut StringsTest_StringOOMNewStringFromUtf8_Test),
    pub TestBody: unsafe fn(*mut StringsTest_StringOOMNewStringFromUtf8_Test),
    pub Setup: unsafe fn(*mut StringsTest_StringOOMNewStringFromUtf8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_StringOOMNewStringFromUtf8_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_StringOOMNewStringFromUtf8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_StringOOMNewStringFromUtf8_Test_vtable {
        destroy: StringsTest_StringOOMNewStringFromUtf8_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_StringOOMNewStringFromUtf8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_StringOOMNewStringFromUtf8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_StringOOMNewStringFromUtf8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_StringOOMNewStringFromUtf8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        let mut dummy = rt::room!(UniqueArray<i8, *mut i8>);
        UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(
            &raw mut dummy,
            StringsTest_StringOOMNewStringFromUtf8_Test_TestBody_invalid as usize,
        );
        let _dummy = rt::guard(&raw mut dummy);
        rt::memset(
            UniqueArray::<i8, *mut i8>::begin(&raw const dummy) as *mut rt::c_void,
            0i32,
            UniqueArray::<i8, *mut i8>::size(&raw const dummy).wrapping_mul(size_of::<i8>()),
        );
        rt::check!(
            Factory::NewStringFromUtf8(
                crate::src::execution::isolate::Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8>::new_T(
                    UniqueArray::<i8, *mut i8>::begin(&raw const dummy),
                    UniqueArray::<i8, *mut i8>::size(&raw const dummy)
                ),
                allocation_type::kYoung
            )
            .base
            .is_null(),
            V8_Fatal,
            c"isolate->factory()->NewStringFromUtf8({dummy.begin(), dummy.size()}).is_null()"
        );
        rt::memset(
            UniqueArray::<i8, *mut i8>::begin(&raw const dummy) as *mut rt::c_void,
            0x20i32,
            UniqueArray::<i8, *mut i8>::size(&raw const dummy).wrapping_mul(size_of::<i8>()),
        );
        rt::check!(
            crate::src::execution::isolate::Isolate::has_exception(isolate),
            V8_Fatal,
            c"isolate->has_exception()"
        );
        crate::src::execution::isolate::Isolate::clear_exception(isolate);
    }
}

pub static StringsTest_StringOOMNewStringFromUtf8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_StringOOMNewStringFromUtf8_Test_test_info_() {
    *StringsTest_StringOOMNewStringFromUtf8_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fabe);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringOOMNewStringFromUtf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1742,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1742,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1742,
            ),
            unique_ptr_fabe::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_StringOOMNewStringFromUtf8_Test>>(
                    TestFactoryImpl::<StringsTest_StringOOMNewStringFromUtf8_Test>::internal_new_ad0d3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_StringOOMNewStringFromUtf8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub const StringsTest_StringOOMNewStringFromOneByte_Test_TestBody_invalid: i32 = (String_::kMaxLength + 1) as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringOOMNewStringFromOneByte_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringOOMNewStringFromOneByte_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_StringOOMNewStringFromOneByte_Test),
    pub delete: unsafe fn(*mut StringsTest_StringOOMNewStringFromOneByte_Test),
    pub SetUp: unsafe fn(*mut StringsTest_StringOOMNewStringFromOneByte_Test),
    pub TearDown: unsafe fn(*mut StringsTest_StringOOMNewStringFromOneByte_Test),
    pub TestBody: unsafe fn(*mut StringsTest_StringOOMNewStringFromOneByte_Test),
    pub Setup:
        unsafe fn(*mut StringsTest_StringOOMNewStringFromOneByte_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_StringOOMNewStringFromOneByte_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_StringOOMNewStringFromOneByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_StringOOMNewStringFromOneByte_Test_vtable {
        destroy: StringsTest_StringOOMNewStringFromOneByte_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_StringOOMNewStringFromOneByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_StringOOMNewStringFromOneByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_StringOOMNewStringFromOneByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_StringOOMNewStringFromOneByte_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        let mut dummy = rt::room!(UniqueArray<u8, *mut u8>);
        UniqueArray::<u8, *mut u8>::base_NewForOverwrite_usize_e4919(
            &raw mut dummy,
            StringsTest_StringOOMNewStringFromOneByte_Test_TestBody_invalid as usize,
        );
        let _dummy = rt::guard(&raw mut dummy);
        rt::memset(
            UniqueArray::<u8, *mut u8>::begin(&raw const dummy) as *mut rt::c_void,
            0i32,
            UniqueArray::<u8, *mut u8>::size(&raw const dummy).wrapping_mul(size_of::<u8>()),
        );
        rt::check!(
            FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
                crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                base_Vector_d161b::<u8>::new_T_usize(
                    UniqueArray::<u8, *mut u8>::begin(&raw const dummy),
                    UniqueArray::<u8, *mut u8>::size(&raw const dummy)
                ),
                allocation_type::kYoung
            )
            .base
            .is_null(),
            V8_Fatal,
            c"isolate->factory()->NewStringFromOneByte({dummy.begin(), dummy.size()}).is_null()"
        );
        rt::memset(
            UniqueArray::<u8, *mut u8>::begin(&raw const dummy) as *mut rt::c_void,
            0x20i32,
            UniqueArray::<u8, *mut u8>::size(&raw const dummy).wrapping_mul(size_of::<u8>()),
        );
        rt::check!(
            crate::src::execution::isolate::Isolate::has_exception(isolate),
            V8_Fatal,
            c"isolate->has_exception()"
        );
        crate::src::execution::isolate::Isolate::clear_exception(isolate);
    }
}

pub static StringsTest_StringOOMNewStringFromOneByte_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_StringOOMNewStringFromOneByte_Test_test_info_() {
    *StringsTest_StringOOMNewStringFromOneByte_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cec3);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringOOMNewStringFromOneByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1743,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1743,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1743,
            ),
            unique_ptr_cec3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_StringOOMNewStringFromOneByte_Test>>(
                    TestFactoryImpl::<StringsTest_StringOOMNewStringFromOneByte_Test>::internal_new_b5af7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_StringOOMNewStringFromOneByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_FormatMessage_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_FormatMessage_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_FormatMessage_Test),
    pub delete: unsafe fn(*mut StringsTest_FormatMessage_Test),
    pub SetUp: unsafe fn(*mut StringsTest_FormatMessage_Test),
    pub TearDown: unsafe fn(*mut StringsTest_FormatMessage_Test),
    pub TestBody: unsafe fn(*mut StringsTest_FormatMessage_Test),
    pub Setup: unsafe fn(*mut StringsTest_FormatMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_FormatMessage_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_FormatMessage_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_FormatMessage_Test_vtable {
            destroy: StringsTest_FormatMessage_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_FormatMessage_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_FormatMessage_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_FormatMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_FormatMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        let arg0 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"arg0".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let arg1 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"arg1".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let arg2 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"arg2".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let result = DirectHandle::<String_>::internal_new_T_674_f08ef(
            MessageFormatter::TryFormat(
                isolate,
                message_template::kPropertyNotFunction,
                VectorOf_265::<DirectHandle<String_>>(initializer_list::<DirectHandle<String_>> {
                    __begin_: &[arg0, arg1, arg2] as *const [DirectHandle<String_>; 3] as *const DirectHandle<String_>,
                    __size_: 3,
                }),
            )
            .ToHandleChecked(),
        );
        let expected = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"'arg0' returned for property 'arg1' of object 'arg2' is not a function".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::check!(
            String_::Equals_Isolate_ptr(isolate, result, expected),
            V8_Fatal,
            c"String::Equals(isolate, result, expected)"
        );
    }
}

pub static StringsTest_FormatMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_FormatMessage_Test_test_info_() {
    *StringsTest_FormatMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d5dd);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FormatMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1747,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1747,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1747,
            ),
            unique_ptr_d5dd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_FormatMessage_Test>>(TestFactoryImpl::<
                    StringsTest_FormatMessage_Test,
                >::internal_new_01f4c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_FormatMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Regress609831_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_Regress609831_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_Regress609831_Test),
    pub delete: unsafe fn(*mut StringsTest_Regress609831_Test),
    pub SetUp: unsafe fn(*mut StringsTest_Regress609831_Test),
    pub TearDown: unsafe fn(*mut StringsTest_Regress609831_Test),
    pub TestBody: unsafe fn(*mut StringsTest_Regress609831_Test),
    pub Setup: unsafe fn(*mut StringsTest_Regress609831_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_Regress609831_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_Regress609831_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_Regress609831_Test_vtable {
            destroy: StringsTest_Regress609831_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_Regress609831_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_Regress609831_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_Regress609831_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_Regress609831_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        {
            let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"String.fromCharCode(32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32)".as_ptr());
            rt::check!(
                IsSeqOneByteString(
                    Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const result) as *const Data, false)
                        .internal_op_deref_const_1a7e3()
                ),
                V8_Fatal,
                c"IsSeqOneByteString(*v8::Utils::OpenDirectHandle(*result))"
            );
        }
        {
            let _scope_2 = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
            let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"String.fromCharCode(432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432)".as_ptr());
            rt::check!(
                IsSeqTwoByteString(
                    Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const result) as *const Data, false)
                        .internal_op_deref_const_1a7e3()
                ),
                V8_Fatal,
                c"IsSeqTwoByteString(*v8::Utils::OpenDirectHandle(*result))"
            );
        }
    }
}

pub static StringsTest_Regress609831_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_Regress609831_Test_test_info_() {
    *StringsTest_Regress609831_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9668);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress609831".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1766,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1766,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1766,
            ),
            unique_ptr_9668::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_Regress609831_Test>>(TestFactoryImpl::<
                    StringsTest_Regress609831_Test,
                >::internal_new_ceee5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_Regress609831_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ExternalStringIndexOf_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ExternalStringIndexOf_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_ExternalStringIndexOf_Test),
    pub delete: unsafe fn(*mut StringsTest_ExternalStringIndexOf_Test),
    pub SetUp: unsafe fn(*mut StringsTest_ExternalStringIndexOf_Test),
    pub TearDown: unsafe fn(*mut StringsTest_ExternalStringIndexOf_Test),
    pub TestBody: unsafe fn(*mut StringsTest_ExternalStringIndexOf_Test),
    pub Setup: unsafe fn(*mut StringsTest_ExternalStringIndexOf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_ExternalStringIndexOf_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_ExternalStringIndexOf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_ExternalStringIndexOf_Test_vtable {
        destroy: StringsTest_ExternalStringIndexOf_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_ExternalStringIndexOf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_ExternalStringIndexOf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_ExternalStringIndexOf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_ExternalStringIndexOf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let raw_string: *const i8 = c"abcdefghijklmnopqrstuvwxyz".as_ptr();
        let string = MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
            &mut crate::include::v8_primitive::String_::NewExternalOneByte(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                rt::new_at(
                    rt::operator_new(size_of::<StaticOneByteResource>()) as *mut StaticOneByteResource,
                    StaticOneByteResource::new(raw_string),
                ) as *mut String__ExternalOneByteStringResource,
            ),
        );
        let global = Context::Global(Local::<Context>::op_arrow(&WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::v8_context::<WithDefaultPlatformMixin<Test>>(
            this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        )));
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const global),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"external".as_ptr(),
            )),
            Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(string),
        ));
        let mut source: [i8; 22] = const { rt::chars(b"external.indexOf('%')") };
        let mut i: usize = 0;
        while i < rt::strlen(raw_string) {
            source[18] = *raw_string.add(i);
            let result_position = i as i32;
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                result_position,
                Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                    Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        &raw mut source as *const i8,
                    )),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"result_position == RunJS(source)->Int32Value(v8_context()).FromJust()");
            i = i.wrapping_add(1);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            -1,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"external.indexOf('abcdefghijklmnopqrstuvwxyz%%%%%%')".as_ptr(),
                )),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"-1 == RunJS(\"external.indexOf('abcdefghijklmnopqrstuvwxyz%%%%%%')\") ->Int32Value(v8_context()) .FromJust()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"external.indexOf('', 1)".as_ptr(),
                )),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == RunJS(\"external.indexOf('', 1)\")->Int32Value(v8_context()).FromJust()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            -1,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"external.indexOf('a', 1)".as_ptr(),
                )),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"-1 == RunJS(\"external.indexOf('a', 1)\")->Int32Value(v8_context()).FromJust()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            -1,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"external.indexOf('$')".as_ptr(),
                )),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"-1 == RunJS(\"external.indexOf('$')\")->Int32Value(v8_context()).FromJust()");
    }
}

pub static StringsTest_ExternalStringIndexOf_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_ExternalStringIndexOf_Test_test_info_() {
    *StringsTest_ExternalStringIndexOf_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6b00);
            string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ExternalStringIndexOf".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1786,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1786,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1786,
                ),
                unique_ptr_6b00::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_ExternalStringIndexOf_Test>>(
                        TestFactoryImpl::<StringsTest_ExternalStringIndexOf_Test>::internal_new_71dd3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StringsTest_ExternalStringIndexOf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexData {
    pub string: *const i8,
    pub is_array_index: bool,
    pub array_index: u32,
    pub is_integer_index: bool,
    pub integer_index: usize,
}

pub unsafe fn TestString(isolate: *mut crate::src::execution::isolate::Isolate, data: *const IndexData) {
    let s = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            (*data).string,
            allocation_type::kYoung,
        ),
    );
    if (*data).is_array_index {
        let mut index: u32 = 0;
        rt::check!(
            String_::AsArrayIndex(s.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw mut index),
            V8_Fatal,
            c"s->AsArrayIndex(&index)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3((*data).array_index, index);
        rt::check!(_cmp, V8_Fatal, c"data.array_index == index");
    }
    if (*data).is_integer_index {
        let mut index: usize = 0;
        rt::check!(
            String_::AsIntegerIndex(s.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw mut index),
            V8_Fatal,
            c"s->AsIntegerIndex(&index)"
        );
        let _cmp = CmpEQImpl_usize_usize((*data).integer_index, index);
        rt::check!(_cmp, V8_Fatal, c"data.integer_index == index");
        rt::check!(
            Name::IsIntegerIndex(Name::EnsureRawHash(
                s.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name
            )),
            V8_Fatal,
            c"String::IsIntegerIndex(s->EnsureRawHash())"
        );
        rt::check!(
            Name::HasHashCode(s.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
            V8_Fatal,
            c"s->HasHashCode()"
        );
    }
    if !Name::HasHashCode(s.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name) {
        Name::EnsureHash(s.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name);
    }
    rt::check!(
        Name::HasHashCode(s.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
        V8_Fatal,
        c"s->HasHashCode()"
    );
    if !(*data).is_integer_index {
        rt::check!(
            Name::IsHash(Name::raw_hash_field(s.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name)),
            V8_Fatal,
            c"String::IsHash(s->raw_hash_field())"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_HashArrayIndexStrings_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_HashArrayIndexStrings_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_HashArrayIndexStrings_Test),
    pub delete: unsafe fn(*mut StringsTest_HashArrayIndexStrings_Test),
    pub SetUp: unsafe fn(*mut StringsTest_HashArrayIndexStrings_Test),
    pub TearDown: unsafe fn(*mut StringsTest_HashArrayIndexStrings_Test),
    pub TestBody: unsafe fn(*mut StringsTest_HashArrayIndexStrings_Test),
    pub Setup: unsafe fn(*mut StringsTest_HashArrayIndexStrings_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_HashArrayIndexStrings_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_HashArrayIndexStrings_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_HashArrayIndexStrings_Test_vtable {
        destroy: StringsTest_HashArrayIndexStrings_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_HashArrayIndexStrings_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_HashArrayIndexStrings_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_HashArrayIndexStrings_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_HashArrayIndexStrings_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let seed = HashSeed::new_Isolate_ptr(isolate);
        // value
        // length
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(
                StringHasher::MakeArrayIndexHash_HashSeed(0, 1, seed),
            ),
            Name::hash(
                FactoryBase::<Factory>::internal_zero_string_c9166(crate::src::execution::isolate::Isolate::factory(
                    isolate,
                ) as *mut FactoryBase<Factory>)
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const Name,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Name::HashBits::decode(StringHasher::MakeArrayIndexHash( 0 , 1 , seed)) == isolate->factory()->zero_string()->hash()");
        // value
        // length
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(
                StringHasher::MakeArrayIndexHash_HashSeed(1, 1, seed),
            ),
            Name::hash(
                FactoryBase::<Factory>::internal_one_string_4ef42(crate::src::execution::isolate::Isolate::factory(
                    isolate,
                ) as *mut FactoryBase<Factory>)
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const Name,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Name::HashBits::decode(StringHasher::MakeArrayIndexHash( 1 , 1 , seed)) == isolate->factory()->one_string()->hash()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            0,
            StringHasher::DecodeArrayIndexFromHashField_HashSeed(
                Name::raw_hash_field(
                    FactoryBase::<Factory>::internal_zero_string_c9166(
                        crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    )
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Name,
                ),
                seed,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0u == StringHasher::DecodeArrayIndexFromHashField( isolate->factory()->zero_string()->raw_hash_field(), seed)");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            1,
            StringHasher::DecodeArrayIndexFromHashField_HashSeed(
                Name::raw_hash_field(
                    FactoryBase::<Factory>::internal_one_string_4ef42(crate::src::execution::isolate::Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>)
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const Name,
                ),
                seed,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1u == StringHasher::DecodeArrayIndexFromHashField( isolate->factory()->one_string()->raw_hash_field(), seed)");
        // Valid length but not index.
        let mut tests: [IndexData; 16] = [
            IndexData {
                string: rt::EMPTY.as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"123no".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"12345".as_ptr(),
                is_array_index: true,
                array_index: 12345,
                is_integer_index: true,
                integer_index: 12345,
            },
            IndexData {
                string: c"12345678".as_ptr(),
                is_array_index: true,
                array_index: 12345678,
                is_integer_index: true,
                integer_index: 12345678,
            },
            IndexData {
                string: c"1000000".as_ptr(),
                is_array_index: true,
                array_index: 1000000,
                is_integer_index: true,
                integer_index: 1000000,
            },
            IndexData {
                string: c"9999999".as_ptr(),
                is_array_index: true,
                array_index: 9999999,
                is_integer_index: true,
                integer_index: 9999999,
            },
            IndexData {
                string: c"10000000".as_ptr(),
                is_array_index: true,
                array_index: 10000000,
                is_integer_index: true,
                integer_index: 10000000,
            },
            /* max cached index */
            IndexData {
                string: c"16777215".as_ptr(),
                is_array_index: true,
                array_index: 16777215,
                is_integer_index: true,
                integer_index: 16777215,
            },
            IndexData {
                string: c"99999999".as_ptr(),
                is_array_index: true,
                array_index: 99999999,
                is_integer_index: true,
                integer_index: 99999999,
            },
            IndexData {
                string: c"4294967294".as_ptr(),
                is_array_index: true,
                array_index: 0xfffffffe,
                is_integer_index: true,
                integer_index: 0xfffffffe,
            },
            IndexData {
                string: c"4294967295".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: true,
                integer_index: 4294967295,
            },
            IndexData {
                string: c"4294967296".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: true,
                integer_index: 4294967296,
            },
            IndexData {
                string: c"9007199254740991".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: true,
                integer_index: 0x1fffffffffffff,
            },
            IndexData {
                string: c"9007199254740992".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"18446744073709551615".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"18446744073709551616".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
        ];
        let mut i: i32 = 0;
        let n = rt::len(&raw const tests) as i32;
        while i < n {
            TestString(isolate, (&raw mut tests as *mut IndexData).offset(i as isize));
            i = i.wrapping_add(1);
        }
    }
}

pub static StringsTest_HashArrayIndexStrings_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_HashArrayIndexStrings_Test_test_info_() {
    *StringsTest_HashArrayIndexStrings_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f95d);
            string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"HashArrayIndexStrings".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1850,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1850,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1850,
                ),
                unique_ptr_f95d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_HashArrayIndexStrings_Test>>(
                        TestFactoryImpl::<StringsTest_HashArrayIndexStrings_Test>::internal_new_c36e8(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StringsTest_HashArrayIndexStrings_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ArrayIndexHashRoundTrip_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_ArrayIndexHashRoundTrip_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_ArrayIndexHashRoundTrip_Test),
    pub delete: unsafe fn(*mut StringsTest_ArrayIndexHashRoundTrip_Test),
    pub SetUp: unsafe fn(*mut StringsTest_ArrayIndexHashRoundTrip_Test),
    pub TearDown: unsafe fn(*mut StringsTest_ArrayIndexHashRoundTrip_Test),
    pub TestBody: unsafe fn(*mut StringsTest_ArrayIndexHashRoundTrip_Test),
    pub Setup: unsafe fn(*mut StringsTest_ArrayIndexHashRoundTrip_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_ArrayIndexHashRoundTrip_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_ArrayIndexHashRoundTrip_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_ArrayIndexHashRoundTrip_Test_vtable {
        destroy: StringsTest_ArrayIndexHashRoundTrip_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_ArrayIndexHashRoundTrip_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_ArrayIndexHashRoundTrip_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_ArrayIndexHashRoundTrip_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_ArrayIndexHashRoundTrip_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let seed = HashSeed::new_Isolate_ptr(isolate);
        let max_value: u32 = (1 << Name::kArrayIndexValueBits) - 1;
        let mut value: u32 = 0;
        while value <= max_value {
            let length: u32 = if value == 0 { 1 } else { rt::f64_to_u32(log10_u32_0(value)).wrapping_add(1) };
            let raw_hash_field = StringHasher::MakeArrayIndexHash_HashSeed(value, length, seed);
            let decoded = StringHasher::DecodeArrayIndexFromHashField_HashSeed(raw_hash_field, seed);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(value, decoded);
            rt::check!(_cmp, V8_Fatal, c"value == decoded");
            value = value.wrapping_add(1);
        }
    }
}

pub static StringsTest_ArrayIndexHashRoundTrip_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_ArrayIndexHashRoundTrip_Test_test_info_() {
    *StringsTest_ArrayIndexHashRoundTrip_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b72f);
            string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ArrayIndexHashRoundTrip".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        1896,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1896,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                    1896,
                ),
                unique_ptr_b72f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_ArrayIndexHashRoundTrip_Test>>(
                        TestFactoryImpl::<StringsTest_ArrayIndexHashRoundTrip_Test>::internal_new_e6dcc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StringsTest_ArrayIndexHashRoundTrip_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringEquals_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_StringEquals_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_StringEquals_Test),
    pub delete: unsafe fn(*mut StringsTest_StringEquals_Test),
    pub SetUp: unsafe fn(*mut StringsTest_StringEquals_Test),
    pub TearDown: unsafe fn(*mut StringsTest_StringEquals_Test),
    pub TestBody: unsafe fn(*mut StringsTest_StringEquals_Test),
    pub Setup: unsafe fn(*mut StringsTest_StringEquals_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_StringEquals_Test_VTABLE: rt::Const<(rt::VTable<StringsTest_StringEquals_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTest_StringEquals_Test_vtable {
            destroy: StringsTest_StringEquals_Test::dtor,
            delete: |p0| unsafe {
                StringsTest_StringEquals_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringsTest_StringEquals_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringsTest_StringEquals_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_StringEquals_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let foo_str = crate::include::v8_primitive::String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(
            isolate,
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        );
        let bar_str = crate::include::v8_primitive::String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(
            isolate,
            c"bar".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        );
        let foo_str2 = crate::include::v8_primitive::String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(
            isolate,
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        );
        let two_byte_source = AsciiToTwoByteString(c"foo".as_ptr());
        let foo_two_byte_str = MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
            &mut crate::include::v8_primitive::String_::NewFromTwoByte(
                isolate,
                two_byte_source,
                new_string_type::kNormal,
                -1,
            ),
        );
        internal_DeleteArray_T_63_f1433::<u16>(two_byte_source);
        rt::check!(
            crate::include::v8_primitive::String_::StringEquals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const foo_str),
                foo_str
            ),
            V8_Fatal,
            c"foo_str->StringEquals(foo_str)"
        );
        rt::check!(
            !crate::include::v8_primitive::String_::StringEquals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const foo_str),
                bar_str
            ),
            V8_Fatal,
            c"!foo_str->StringEquals(bar_str)"
        );
        rt::check!(
            crate::include::v8_primitive::String_::StringEquals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const foo_str),
                foo_str2
            ),
            V8_Fatal,
            c"foo_str->StringEquals(foo_str2)"
        );
        rt::check!(
            crate::include::v8_primitive::String_::StringEquals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const foo_str),
                foo_two_byte_str
            ),
            V8_Fatal,
            c"foo_str->StringEquals(foo_two_byte_str)"
        );
        rt::check!(
            !crate::include::v8_primitive::String_::StringEquals(
                Local::<crate::include::v8_primitive::String_>::op_arrow(&raw const bar_str),
                foo_str2
            ),
            V8_Fatal,
            c"!bar_str->StringEquals(foo_str2)"
        );
    }
}

pub static StringsTest_StringEquals_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_StringEquals_Test_test_info_() {
    *StringsTest_StringEquals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ea9);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringEquals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1913,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1913,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1913,
            ),
            unique_ptr_8ea9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_StringEquals_Test>>(TestFactoryImpl::<
                    StringsTest_StringEquals_Test,
                >::internal_new_f3036(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_StringEquals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Show that it is possible to internalize an external string without a copy, as
/// long as it is not uncached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalString_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalString_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_InternalizeExternalString_Test),
    pub delete: unsafe fn(*mut StringsTest_InternalizeExternalString_Test),
    pub SetUp: unsafe fn(*mut StringsTest_InternalizeExternalString_Test),
    pub TearDown: unsafe fn(*mut StringsTest_InternalizeExternalString_Test),
    pub TestBody: unsafe fn(*mut StringsTest_InternalizeExternalString_Test),
    pub Setup: unsafe fn(*mut StringsTest_InternalizeExternalString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_InternalizeExternalString_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_InternalizeExternalString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_InternalizeExternalString_Test_vtable {
        destroy: StringsTest_InternalizeExternalString_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_InternalizeExternalString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_InternalizeExternalString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_InternalizeExternalString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_InternalizeExternalString_Test_VTABLE.0.0.slots as *const rt::Table;
        // Show that it is possible to internalize an external string without a copy, as
        // long as it is not uncached.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        // Create the string.
        let raw_string: *const i8 = c"external".as_ptr();
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
            OneByteResource::new(StrDup(raw_string), rt::strlen(raw_string)),
        );
        let string = DirectHandle::<String_>::internal_new_T_674_f08ef(
            Factory::NewExternalStringFromOneByte(factory, resource as *mut String__ExternalOneByteStringResource)
                .ToHandleChecked(),
        );
        rt::check!(
            IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsExternalString(*string)"
        );
        // Check it is not uncached.
        let external = internal_Cast_T_SourceLocation_520_cef79::<String_, ExternalString>(
            string,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            !ExternalString::is_uncached(external.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!external->is_uncached()"
        );
        // Internalize successfully, without a copy.
        let internal = Factory::InternalizeString_58::<ExternalString>(factory, external);
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsInternalizedString(*string)"
        );
        rt::check!(string.equals(internal), V8_Fatal, c"string.equals(internal)");
    }
}

pub static StringsTest_InternalizeExternalString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_InternalizeExternalString_Test_test_info_() {
    *StringsTest_InternalizeExternalString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_51f4);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeExternalString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1949,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1949,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1949,
            ),
            unique_ptr_51f4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_InternalizeExternalString_Test>>(
                    TestFactoryImpl::<StringsTest_InternalizeExternalString_Test>::internal_new_5e1ca(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_InternalizeExternalString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Show that it is possible to internalize an external string without a copy, as
/// long as it is not uncached. Two byte version with genuine non-Latin-1
/// content; the 2-byte representation is preserved through internalization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalStringTwoByte_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalStringTwoByte_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByte_Test),
    pub delete: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByte_Test),
    pub SetUp: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByte_Test),
    pub TearDown: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByte_Test),
    pub TestBody: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByte_Test),
    pub Setup:
        unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByte_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_InternalizeExternalStringTwoByte_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_InternalizeExternalStringTwoByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_InternalizeExternalStringTwoByte_Test_vtable {
        destroy: StringsTest_InternalizeExternalStringTwoByte_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_InternalizeExternalStringTwoByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_InternalizeExternalStringTwoByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_InternalizeExternalStringTwoByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_InternalizeExternalStringTwoByte_Test_VTABLE.0.0.slots as *const rt::Table;
        // Show that it is possible to internalize an external string without a copy, as
        // long as it is not uncached. Two byte version with genuine non-Latin-1
        // content; the 2-byte representation is preserved through internalization.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        // Build the buffer explicitly rather than via a u"..." literal: the
        // first code unit is a non-Latin-1 character (U+4E2D) so the content
        // stays 2-byte and the test exercises the in-place external -> internalized
        // path (otherwise internalization canonicalizes to a 1-byte copy; see
        // InternalizeExternalStringTwoByteOneByteContent below). MSVC has had
        // bugs parsing UCN escapes inside char16_t literals, so we sidestep that
        // entirely.
        let data = NewArray::<u16>(StringsTest_InternalizeExternalStringTwoByte_Test_TestBody_kLength);
        *data.add(0) = 0x4E2D;
        *data.add(1) = b'x' as u16;
        *data.add(2) = b't' as u16;
        *data.add(3) = b'e' as u16;
        *data.add(4) = b'r' as u16;
        *data.add(5) = b'n' as u16;
        *data.add(6) = b'a' as u16;
        *data.add(7) = b'l' as u16;
        let resource = rt::new_at(
            rt::operator_new(size_of::<Resource>()) as *mut Resource,
            Resource::new(data, StringsTest_InternalizeExternalStringTwoByte_Test_TestBody_kLength),
        );
        let string = DirectHandle::<String_>::internal_new_T_674_f08ef(
            Factory::NewExternalStringFromTwoByte(factory, resource as *mut String__ExternalStringResource)
                .ToHandleChecked(),
        );
        rt::check!(
            IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsExternalString(*string)"
        );
        // Check it is not uncached.
        let external = internal_Cast_T_SourceLocation_520_cef79::<String_, ExternalString>(
            string,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            !ExternalString::is_uncached(external.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!external->is_uncached()"
        );
        // Internalize successfully, without a copy.
        let internal = Factory::InternalizeString_58::<ExternalString>(factory, external);
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsInternalizedString(*string)"
        );
        rt::check!(string.equals(internal), V8_Fatal, c"string.equals(internal)");
    }
}

pub static StringsTest_InternalizeExternalStringTwoByte_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringsTest_InternalizeExternalStringTwoByte_Test_test_info_() {
    *StringsTest_InternalizeExternalStringTwoByte_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ba6);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeExternalStringTwoByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1974,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1974,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1974,
            ),
            unique_ptr_5ba6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringsTest_InternalizeExternalStringTwoByte_Test>>(
                    TestFactoryImpl::<StringsTest_InternalizeExternalStringTwoByte_Test>::internal_new_f3351(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_InternalizeExternalStringTwoByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Build the buffer explicitly rather than via a u"..." literal: the
/// first code unit is a non-Latin-1 character (U+4E2D) so the content
/// stays 2-byte and the test exercises the in-place external -> internalized
/// path (otherwise internalization canonicalizes to a 1-byte copy; see
/// InternalizeExternalStringTwoByteOneByteContent below). MSVC has had
/// bugs parsing UCN escapes inside char16_t literals, so we sidestep that
/// entirely.
pub const StringsTest_InternalizeExternalStringTwoByte_Test_TestBody_kLength: usize = 8;

/// An external 2-byte string whose content fits in one byte is canonicalized
/// to a SeqOneByteString during internalization; identity is NOT preserved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test),
    pub delete: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test),
    pub SetUp: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test),
    pub TearDown: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test),
    pub TestBody: unsafe fn(*mut StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test),
    pub Setup: unsafe fn(
        *mut StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test_vtable {
        destroy: StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // An external 2-byte string whose content fits in one byte is canonicalized
        // to a SeqOneByteString during internalization; identity is NOT preserved.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        let raw_string: *const i8 = c"external".as_ptr();
        let resource = rt::new_at(
            rt::operator_new(size_of::<Resource>()) as *mut Resource,
            Resource::new(AsciiToTwoByteString(raw_string), rt::strlen(raw_string)),
        );
        let string = DirectHandle::<String_>::internal_new_T_674_f08ef(
            Factory::NewExternalStringFromTwoByte(factory, resource as *mut String__ExternalStringResource)
                .ToHandleChecked(),
        );
        rt::check!(
            IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsExternalString(*string)"
        );
        rt::check!(
            String_::IsTwoByteRepresentation(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"string->IsTwoByteRepresentation()"
        );
        let external = internal_Cast_T_SourceLocation_520_cef79::<String_, ExternalString>(
            string,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            !ExternalString::is_uncached(external.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!external->is_uncached()"
        );
        let internal = Factory::InternalizeString_58::<ExternalString>(factory, external);
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(internal.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsInternalizedString(*internal)"
        );
        rt::check!(
            String_::IsOneByteRepresentation(internal.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"internal->IsOneByteRepresentation()"
        );
        rt::check!(!string.equals(internal), V8_Fatal, c"!string.equals(internal)");
        // The original external string is left untouched (no in-place transition).
        rt::check!(
            !IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!IsInternalizedString(*string)"
        );
    }
}

pub static StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test_test_info_() {
    *StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_66bf);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeExternalStringTwoByteOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2012,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2012,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2012,
            ),
            unique_ptr_66bf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test>,
                >(TestFactoryImpl::<
                    StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test,
                >::internal_new_0a843());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_InternalizeExternalStringTwoByteOneByteContent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalOneByteResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: *const i8,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalOneByteResource_vtable {
    pub destroy: unsafe fn(*mut UncachedExternalOneByteResource),
    pub delete: unsafe fn(*mut UncachedExternalOneByteResource),
    pub IsCacheable: unsafe fn(*const UncachedExternalOneByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut UncachedExternalOneByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const UncachedExternalOneByteResource) -> usize,
    pub EstimateSharedMemoryUsage: unsafe fn(
        *const UncachedExternalOneByteResource,
        *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
    ),
    pub Dispose: unsafe fn(*mut UncachedExternalOneByteResource),
    pub Lock: unsafe fn(*const UncachedExternalOneByteResource),
    pub Unlock: unsafe fn(*const UncachedExternalOneByteResource),
    pub data: unsafe fn(*const UncachedExternalOneByteResource) -> *const i8,
    pub length: unsafe fn(*const UncachedExternalOneByteResource) -> usize,
}

pub static UncachedExternalOneByteResource_VTABLE: rt::Const<(rt::VTable<UncachedExternalOneByteResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UncachedExternalOneByteResource_vtable {
            destroy: UncachedExternalOneByteResource::dtor,
            delete: |p0| unsafe {
                UncachedExternalOneByteResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: UncachedExternalOneByteResource::IsCacheable,
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: UncachedExternalOneByteResource::data,
            length: UncachedExternalOneByteResource::length,
        },
    },));

impl UncachedExternalOneByteResource {
    #[inline]
    pub unsafe fn new(data: *const i8) -> Self {
        let mut this =
            Self { base: String__ExternalOneByteStringResource::new(), data_: data, length_: rt::strlen(data) };
        this.base.base.vptr = &raw const UncachedExternalOneByteResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const UncachedExternalOneByteResource_VTABLE.0.0.slots as *const rt::Table;
        internal_DeleteArray_T_63_a7703::<i8>((*this).data_);
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }

    #[inline]
    pub unsafe fn IsCacheable(this: *const Self) -> bool { false }
}

/// Show that we can internalize an external uncached string, by creating a copy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalStringUncachedWithCopy_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalStringUncachedWithCopy_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopy_Test),
    pub delete: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopy_Test),
    pub SetUp: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopy_Test),
    pub TearDown: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopy_Test),
    pub TestBody: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopy_Test),
    pub Setup: unsafe fn(
        *mut StringsTest_InternalizeExternalStringUncachedWithCopy_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_InternalizeExternalStringUncachedWithCopy_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_InternalizeExternalStringUncachedWithCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_InternalizeExternalStringUncachedWithCopy_Test_vtable {
        destroy: StringsTest_InternalizeExternalStringUncachedWithCopy_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_InternalizeExternalStringUncachedWithCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_InternalizeExternalStringUncachedWithCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_InternalizeExternalStringUncachedWithCopy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_InternalizeExternalStringUncachedWithCopy_Test_VTABLE.0.0.slots as *const rt::Table;
        // Show that we can internalize an external uncached string, by creating a copy.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        // Create the string.
        let raw_string: *const i8 = c"external".as_ptr();
        let resource = rt::new_at(
            rt::operator_new(size_of::<UncachedExternalOneByteResource>()) as *mut UncachedExternalOneByteResource,
            UncachedExternalOneByteResource::new(StrDup(raw_string)),
        );
        let string =
            Factory::NewExternalStringFromOneByte(factory, resource as *mut String__ExternalOneByteStringResource)
                .ToHandleChecked();
        rt::check!(
            IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsExternalString(*string)"
        );
        // Check it is uncached.
        let external = internal_Cast_T_SourceLocation_520_d4b93::<String_, ExternalString>(
            string,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            ExternalString::is_uncached(external.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"external->is_uncached()"
        );
        // Internalize successfully, with a copy.
        let internal = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeString::<ExternalString>(
            factory, external,
        ));
        rt::check!(
            !IsInternalizedString_Tagged_HeapObject(external.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"!IsInternalizedString(*external)"
        );
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(internal.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsInternalizedString(*internal)"
        );
    }
}

pub static StringsTest_InternalizeExternalStringUncachedWithCopy_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringsTest_InternalizeExternalStringUncachedWithCopy_Test_test_info_() {
    *StringsTest_InternalizeExternalStringUncachedWithCopy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b6b);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeExternalStringUncachedWithCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2053,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2053,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2053,
            ),
            unique_ptr_4b6b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringsTest_InternalizeExternalStringUncachedWithCopy_Test>,
                >(TestFactoryImpl::<
                    StringsTest_InternalizeExternalStringUncachedWithCopy_Test,
                >::internal_new_bcfd7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_InternalizeExternalStringUncachedWithCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalResource {
    pub base: String__ExternalStringResource,
    pub data_: *const u16,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalResource_vtable {
    pub destroy: unsafe fn(*mut UncachedExternalResource),
    pub delete: unsafe fn(*mut UncachedExternalResource),
    pub IsCacheable: unsafe fn(*const UncachedExternalResource) -> bool,
    pub Unaccount: unsafe fn(*mut UncachedExternalResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const UncachedExternalResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const UncachedExternalResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut UncachedExternalResource),
    pub Lock: unsafe fn(*const UncachedExternalResource),
    pub Unlock: unsafe fn(*const UncachedExternalResource),
    pub data: unsafe fn(*const UncachedExternalResource) -> *const u16,
    pub length: unsafe fn(*const UncachedExternalResource) -> usize,
}

pub static UncachedExternalResource_VTABLE: rt::Const<(rt::VTable<UncachedExternalResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UncachedExternalResource_vtable {
            destroy: UncachedExternalResource::dtor,
            delete: |p0| unsafe {
                UncachedExternalResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: UncachedExternalResource::IsCacheable,
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: UncachedExternalResource::data,
            length: UncachedExternalResource::length,
        },
    },));

impl UncachedExternalResource {
    #[inline]
    pub unsafe fn new(data: *const u16) -> Self {
        let mut this = Self { base: String__ExternalStringResource::new(), data_: data, length_: 0 };
        this.base.base.vptr = &raw const UncachedExternalResource_VTABLE.0.0.slots as *const rt::Table;
        while *data.add(this.length_) != 0 {
            this.length_ = this.length_.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const UncachedExternalResource_VTABLE.0.0.slots as *const rt::Table;
        internal_DeleteArray_T_63_a7703::<u16>((*this).data_);
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }

    #[inline]
    pub unsafe fn IsCacheable(this: *const Self) -> bool { false }
}

/// Show that we can internalize an external uncached string, by creating a copy.
/// Two byte version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test),
    pub delete: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test),
    pub SetUp: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test),
    pub TearDown: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test),
    pub TestBody: unsafe fn(*mut StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test),
    pub Setup: unsafe fn(
        *mut StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test_vtable {
        destroy: StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Show that we can internalize an external uncached string, by creating a copy.
        // Two byte version.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        // Create the string.
        let raw_string: *const i8 = c"external".as_ptr();
        let resource = rt::new_at(
            rt::operator_new(size_of::<UncachedExternalResource>()) as *mut UncachedExternalResource,
            UncachedExternalResource::new(AsciiToTwoByteString(raw_string)),
        );
        let string = Factory::NewExternalStringFromTwoByte(factory, resource as *mut String__ExternalStringResource)
            .ToHandleChecked();
        rt::check!(
            IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsExternalString(*string)"
        );
        // Check it is uncached.
        let external = internal_Cast_T_SourceLocation_520_d4b93::<String_, ExternalString>(
            string,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            ExternalString::is_uncached(external.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"external->is_uncached()"
        );
        // Internalize successfully, with a copy.
        rt::check!(
            !IsInternalizedString_Tagged_HeapObject(external.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"!IsInternalizedString(*external)"
        );
        let internal = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeString::<ExternalString>(
            factory, external,
        ));
        rt::check!(
            !IsInternalizedString_Tagged_HeapObject(external.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"!IsInternalizedString(*external)"
        );
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(internal.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsInternalizedString(*internal)"
        );
    }
}

pub static StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test_test_info_() {
    *StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bfdf);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeExternalStringUncachedWithCopyTwoByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2095,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2095,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2095,
            ),
            unique_ptr_bfdf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test>,
                >(TestFactoryImpl::<
                    StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test,
                >::internal_new_7db52());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_InternalizeExternalStringUncachedWithCopyTwoByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Show that we cache the data pointer for internal, external and uncached
/// strings with cacheable resources through MakeExternal. One byte version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_CheckCachedDataInternalExternalUncachedString_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_CheckCachedDataInternalExternalUncachedString_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedString_Test),
    pub delete: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedString_Test),
    pub SetUp: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedString_Test),
    pub TearDown: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedString_Test),
    pub TestBody: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedString_Test),
    pub Setup: unsafe fn(
        *mut StringsTest_CheckCachedDataInternalExternalUncachedString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_CheckCachedDataInternalExternalUncachedString_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_CheckCachedDataInternalExternalUncachedString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_CheckCachedDataInternalExternalUncachedString_Test_vtable {
        destroy: StringsTest_CheckCachedDataInternalExternalUncachedString_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_CheckCachedDataInternalExternalUncachedString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_CheckCachedDataInternalExternalUncachedString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_CheckCachedDataInternalExternalUncachedString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_CheckCachedDataInternalExternalUncachedString_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Show that we cache the data pointer for internal, external and uncached
        // strings with cacheable resources through MakeExternal. One byte version.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        // The string needs to be large enough to be externalizable in-place
        // (>= sizeof(UncachedExternalString)), but too small for a cached
        // ExternalString (< sizeof(ExternalString)).
        let raw_small: *const i8 = c"smol".as_ptr();
        let string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeString_String_(
            factory,
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                raw_small,
                allocation_type::kYoung,
            ),
        ));
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
            OneByteResource::new(StrDup(raw_small), rt::strlen(raw_small)),
        );
        // Check it is external, internalized, and uncached with a cacheable resource.
        String_::MakeExternal_ExternalOneByteStringResource_ptr(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            string,
            resource as *mut String__ExternalOneByteStringResource,
        );
        rt::check!(
            String_::IsOneByteRepresentation(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"string->IsOneByteRepresentation()"
        );
        rt::check!(
            IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsExternalString(*string)"
        );
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsInternalizedString(*string)"
        );
        // Check that the external string is uncached, its resource is cacheable, and
        // that we indeed cached it.
        let external_string = internal_Cast_T_SourceLocation_520_cef79::<String_, ExternalOneByteString>(
            string,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            ExternalString::is_uncached(
                external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const ExternalString
            ),
            V8_Fatal,
            c"external_string->is_uncached()"
        );
        let this_2 =
            ExternalOneByteString::resource(external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                as *const String__ExternalStringResourceBase;
        rt::check!(
            ((**(this_2 as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(this_2),
            V8_Fatal,
            c"external_string->resource()->IsCacheable()"
        );
        rt::check!(
            !String__ExternalOneByteStringResource::cached_data(ExternalOneByteString::resource(
                external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ))
            .is_null(),
            V8_Fatal,
            c"(external_string->resource()->cached_data()) != nullptr"
        );
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<i8>(
            String__ExternalOneByteStringResource::cached_data(ExternalOneByteString::resource(
                external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
            {
                let this_3 = ExternalOneByteString::resource(
                    external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                );
                ((**(this_3 as *const *const String__ExternalOneByteStringResource_vtable)).data)(this_3)
            },
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"external_string->resource()->cached_data() == external_string->resource()->data()"
        );
    }
}

pub static StringsTest_CheckCachedDataInternalExternalUncachedString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringsTest_CheckCachedDataInternalExternalUncachedString_Test_test_info_() {
    *StringsTest_CheckCachedDataInternalExternalUncachedString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_feb6);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckCachedDataInternalExternalUncachedString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2120,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2120,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2120,
            ),
            unique_ptr_feb6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringsTest_CheckCachedDataInternalExternalUncachedString_Test>,
                >(TestFactoryImpl::<
                    StringsTest_CheckCachedDataInternalExternalUncachedString_Test,
                >::internal_new_eb225());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_CheckCachedDataInternalExternalUncachedString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Show that we cache the data pointer for internal, external and uncached
/// strings with cacheable resources through MakeExternal. Two byte version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test_vtable {
    pub destroy: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test),
    pub delete: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test),
    pub SetUp: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test),
    pub TearDown: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test),
    pub TestBody: unsafe fn(*mut StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test),
    pub Setup: unsafe fn(
        *mut StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test_VTABLE: rt::Const<(
    rt::VTable<StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test_vtable {
        destroy: StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test::dtor,
        delete: |p0| unsafe {
            StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Show that we cache the data pointer for internal, external and uncached
        // strings with cacheable resources through MakeExternal. Two byte version.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        )));
        // The string needs to be large enough to be externalizable in-place
        // (>= sizeof(UncachedExternalString)), but too small for a cached
        // ExternalString (< sizeof(ExternalString)).
        let raw_small: *const u16 = (const { &rt::utf16::<3>("🤓") }).as_ptr();
        let mut len: usize = 0;
        let two_byte = AsciiToTwoByteString_u16_ptr(raw_small, &raw mut len) as *const u16;
        let string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeString_String_(
            factory,
            Factory::NewStringFromTwoByte(
                factory,
                base_VectorOf_T_usize_249_128b5::<u16>(two_byte, len),
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        ));
        let resource =
            rt::new_at(rt::operator_new(size_of::<Resource>()) as *mut Resource, Resource::new(two_byte, len));
        // Check it is external, internalized, and uncached with a cacheable resource.
        String_::MakeExternal(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            string,
            resource as *mut String__ExternalStringResource,
        );
        rt::check!(
            String_::IsTwoByteRepresentation(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"string->IsTwoByteRepresentation()"
        );
        rt::check!(
            IsExternalString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsExternalString(*string)"
        );
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"IsInternalizedString(*string)"
        );
        // Check that the external string is uncached, its resource is cacheable, and
        // that we indeed cached it.
        let external_string = internal_Cast_T_SourceLocation_520_cef79::<String_, ExternalTwoByteString>(
            string,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            ExternalString::is_uncached(
                external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const ExternalString
            ),
            V8_Fatal,
            c"external_string->is_uncached()"
        );
        let this_2 =
            ExternalTwoByteString::resource(external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                as *const String__ExternalStringResourceBase;
        rt::check!(
            ((**(this_2 as *const *const String__ExternalStringResourceBase_vtable)).IsCacheable)(this_2),
            V8_Fatal,
            c"external_string->resource()->IsCacheable()"
        );
        rt::check!(
            !String__ExternalStringResource::cached_data(ExternalTwoByteString::resource(
                external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ))
            .is_null(),
            V8_Fatal,
            c"(external_string->resource()->cached_data()) != nullptr"
        );
        let _cmp = base_CmpEQImpl_T_T_424_c67f9::<u16>(
            String__ExternalStringResource::cached_data(ExternalTwoByteString::resource(
                external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )),
            {
                let this_3 = ExternalTwoByteString::resource(
                    external_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                );
                ((**(this_3 as *const *const String__ExternalStringResource_vtable)).data)(this_3)
            },
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"external_string->resource()->cached_data() == external_string->resource()->data()"
        );
    }
}

pub static StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test_test_info_() {
    *StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4970);
        string::ctor_0(t_1.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckCachedDataInternalExternalUncachedStringTwoByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2153,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2153,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2153,
            ),
            unique_ptr_4970::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test>,
                >(TestFactoryImpl::<
                    StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test,
                >::internal_new_6e774());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTest_CheckCachedDataInternalExternalUncachedStringTwoByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_vtable {
    pub destroy: unsafe fn(*mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test),
    pub delete: unsafe fn(*mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test),
    pub SetUp: unsafe fn(*mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test),
    pub TearDown: unsafe fn(*mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test),
    pub TestBody: unsafe fn(*mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test),
    pub Setup: unsafe fn(
        *mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_VTABLE: rt::Const<(
    rt::VTable<StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_vtable {
        destroy: StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test::dtor,
        delete: |p0| unsafe {
            StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This tag value has been picked arbitrarily between 0 and
        // V8_EXTERNAL_POINTER_TAG_COUNT.
        rt::local!(m, Mutex);
        Mutex::ctor(m);
        let _m = rt::guard(m);
        rt::local!(cv, ConditionVariable);
        ConditionVariable::ctor(cv);
        let _cv = rt::guard(cv);
        rt::local!(
            worker_thread,
            StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread
        );
        StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread::ctor(
            worker_thread,
            m,
            cv,
        );
        let _worker_thread = rt::guard(worker_thread);
        rt::check!(Thread::Start(worker_thread as *mut Thread), V8_Fatal, c"worker_thread.Start()");
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(m));
            if !StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread::DidEnterLoop(worker_thread) {
                ConditionVariable::Wait(cv, m);
            }
        }
        StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread::TerminateExecution(worker_thread);
        Thread::Join(worker_thread as *mut Thread);
    }
}

pub static StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_test_info_() {
    *StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bbf4);
        string::ctor_0(t_1.p(), c"StringsUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckIntlSegmentIteratorTerminateExecutionInterrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2187,
                );
                t_2.live()
            },
            GetTypeId_TestWithPlatform(),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2187,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2187,
            ),
            unique_ptr_bbf4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test>,
                >(TestFactoryImpl::<
                    StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test,
                >::internal_new_24bab());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread {
    pub base: SandboxableThread,
    pub did_enter_loop_: bool,
    pub isolate: *mut Isolate,
    pub m_: *mut Mutex,
    pub cv_: *mut ConditionVariable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread_vtable
{
    pub destroy: unsafe fn(
        *mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread,
    ),
    pub delete: unsafe fn(
        *mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread,
    ),
    pub Run: unsafe fn(
        *mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread,
    ),
    pub NotifyStartedAndDispatch: unsafe fn(
        *mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread,
    ),
    pub Dispatch: unsafe fn(
        *mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread,
    ),
}

impl rt::Destroy
    for StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread,
    ) {
        StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread::dtor(
            this,
        )
    }
}

pub static StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread_VTABLE: rt::Const<(rt::VTable<StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread_vtable { destroy: StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread::dtor, delete: |p0| unsafe {
        StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread::dtor(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, Run: StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread::Run, NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) }, Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) } } },
));

impl StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxableThread::dtor(this as *mut SandboxableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, m: *mut Mutex, cv: *mut ConditionVariable) {
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_i32(c"WorkerThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const StringsUninitializedTest_CheckIntlSegmentIteratorTerminateExecutionInterrupt_Test_TestBody_WorkerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).did_enter_loop_ = false;
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).m_ = m;
        (*this).cv_ = cv;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        let _allocator = rt::guard(&raw mut allocator);
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = allocator.get();
        (*this).isolate = Isolate::New(create_params);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
            let global = ObjectTemplate::New((*this).isolate, Local::<FunctionTemplate>::new());
            let wrapper =
                Local::<Value>::new_T_373::<External>(External::New((*this).isolate, this as *mut rt::c_void, 23));
            Template::Set_Isolate_ptr(
                Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
                (*this).isolate,
                c"notifyCV".as_ptr(),
                Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                    (*this).isolate,
                    Some(Self::NotifyCallback),
                    Local::<Data>::new_T_373::<Value>(wrapper),
                    Local::<Signature>::new(),
                    0,
                    constructor_behavior::kThrow,
                    side_effect_type::kHasNoSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                None_,
            );
            let context = Context::New(
                (*this).isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(try_catch, (*this).isolate);
            let _try_catch = rt::guard(try_catch);
            let result = TryRunJS((*this).isolate, context, c"const kSize = 4 * 1024 * 1024;\nconst baseText = 'Super big, super bad, itty bitty teeny weeny mellow yellow stringy wingy. ';\nlet text = baseText.repeat(((kSize / baseText.length) + 1) | 0);\nlet iter = new Intl.Segmenter('en', { granularity: 'word' }).segment(text);\nnotifyCV(); /* Signal CV that we are ready for interrupt */\nArray.from(iter)\n".as_ptr());
            rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
            rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
        }
        Isolate::Dispose((*this).isolate);
    }

    #[inline]
    pub unsafe fn TerminateExecution(this: *mut Self) { Isolate::TerminateExecution((*this).isolate); }

    #[inline]
    pub unsafe fn NotifyCV(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).m_));
        ConditionVariable::NotifyOne((*this).cv_);
    }

    #[inline]
    pub unsafe fn DidEnterLoop(this: *const Self) -> bool { (*this).did_enter_loop_ }

    #[inline]
    pub unsafe fn Unwrap(value: Local<Value>) -> *mut Self {
        rt::check!(Value::IsExternal(Local::<Value>::op_arrow(&raw const value)), V8_Fatal, c"value->IsExternal()");
        External::Value(Local::<External>::op_arrow(&value.v8_As_const_432_fa655::<External>()), 23) as *mut Self
    }

    #[inline]
    pub unsafe fn NotifyCallback(args: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::Unwrap(
            FunctionCallbackInfo::<Value>::DataV2::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(args)
            .v8_As_const_432_fa655::<Value>(),
        );
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref((*self_).m_));
            (*self_).did_enter_loop_ = true;
        }
        Self::NotifyCV(self_);
    }
}
