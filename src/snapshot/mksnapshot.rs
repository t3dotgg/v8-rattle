// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/mksnapshot.cc

use crate::imports::{__errno_location, exit, ferror, fseek, ftell, fwrite, remove, rewind, stderr, stdout};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_initialization::V8;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, ResourceConstraints};
use crate::include::v8_snapshot::{SnapshotCreator, StartupData, snapshot_creator_function_code_handling};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_TracingController_f7ec3, unique_ptr_Allocator, unique_ptr_i8_array};
use crate::lib::__tree::__Cr___tree_node_c55ed;
use crate::lib::__utility::pair::pair_const_string_i32;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, map_string_i32};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
};
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::opaque::__value_type_string_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::platform::wrappers::Fclose;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins_effects_analyzer::BuiltinsEffectsAnalyzer;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::x64::constants_x64::kMaxPCRelativeCodeRangeInMB;
use crate::src::common::globals::kMaximalCodeRangeSize;
use crate::src::flags::flags::{FlagList, FlagList_HelpOptions, FlagValue, v8_flags};
use crate::src::heap::setup_heap_internal::SetupIsolateDelegate_write_static_roots;
use crate::src::libplatform::default_platform::NewDefaultPlatform;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::embedded::embedded_file_writer::EmbeddedFileWriter;
use crate::src::snapshot::embedded::embedded_file_writer_interface::EmbeddedFileWriterInterface;
use crate::src::snapshot::snapshot::{
    CreateSnapshotDataBlobInternal_SnapshotCreator_ref, Snapshot, WarmUpSnapshotDataBlobInternal,
};
use crate::src::snapshot::static_roots_gen::StaticRootsTableGen;
use crate::src::utils::utils::{PrintF, PrintF__IO_FILE_ptr};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotFileWriter {
    pub snapshot_cpp_path_: *const i8,
    pub snapshot_blob_path_: *const i8,
}

impl SnapshotFileWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { snapshot_cpp_path_: std::ptr::null::<i8>(), snapshot_blob_path_: std::ptr::null::<i8>() }
    }

    #[inline]
    pub unsafe fn SetSnapshotFile(this: *mut Self, snapshot_cpp_file: *const i8) {
        (*this).snapshot_cpp_path_ = snapshot_cpp_file;
    }

    #[inline]
    pub unsafe fn SetStartupBlobFile(this: *mut Self, snapshot_blob_file: *const i8) {
        (*this).snapshot_blob_path_ = snapshot_blob_file;
    }

    #[inline]
    pub unsafe fn WriteSnapshot(this: *const Self, blob: StartupData) {
        // TODO(crbug/633159): if we crash before the files have been fully created,
        // we end up with a corrupted snapshot file. The build step would succeed,
        // but the build target is unusable. Ideally we would write out temporary
        // files and only move them to the final destination as last step.
        let blob_vector = base_Vector_d161b::<u8>::new_T_usize(blob.data as *const u8, blob.raw_size as usize);
        (*this).MaybeWriteSnapshotFile(blob_vector);
        Self::MaybeWriteStartupBlob(this, blob_vector);
    }

    #[inline]
    pub unsafe fn MaybeWriteStartupBlob(this: *const Self, blob: base_Vector_d161b<u8>) {
        if (*this).snapshot_blob_path_.is_null() {
            return;
        }
        let fp = Self::GetFileDescriptorOrDie((*this).snapshot_blob_path_);
        let written = fwrite(blob.begin() as *const rt::c_void, 1, blob.length() as usize, fp);
        Fclose(fp);
        if written != blob.length() as usize {
            PrintF(c"Writing snapshot file failed.. Aborting.\n".as_ptr(), rt::va!());
            remove((*this).snapshot_blob_path_);
            exit(1);
        }
    }

    #[inline]
    pub unsafe fn MaybeWriteSnapshotFile(self, blob: base_Vector_d161b<u8>) {
        if self.snapshot_cpp_path_.is_null() {
            return;
        }
        let fp = Self::GetFileDescriptorOrDie(self.snapshot_cpp_path_);
        Self::WriteSnapshotFilePrefix(fp);
        Self::WriteSnapshotFileData(fp, blob);
        Self::WriteSnapshotFileSuffix(fp);
        Fclose(fp);
    }

    #[inline]
    pub unsafe fn WriteSnapshotFilePrefix(fp: *mut _IO_FILE) {
        rt::fprintf(fp, c"// Autogenerated snapshot file. Do not edit.\n\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"#include \"src/init/v8.h\"\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"#include \"src/base/platform/platform.h\"\n\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"#include \"src/flags/flags.h\"\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"#include \"src/snapshot/snapshot.h\"\n\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"namespace v8 {\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"namespace internal {\n\n".as_ptr(), rt::va!());
    }

    #[inline]
    pub unsafe fn WriteSnapshotFileSuffix(fp: *mut _IO_FILE) {
        rt::fprintf(fp, c"const v8::StartupData* Snapshot::DefaultSnapshotBlob() {\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"  return &blob;\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"}\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"bool Snapshot::ShouldVerifyChecksum(const v8::StartupData* data) {\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"  return v8_flags.verify_snapshot_checksum;\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"}\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"}  // namespace internal\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"}  // namespace v8\n".as_ptr(), rt::va!());
    }

    #[inline]
    pub unsafe fn WriteSnapshotFileData(fp: *mut _IO_FILE, blob: base_Vector_d161b<u8>) {
        rt::fprintf(fp, c"alignas(kPointerAlignment) static const uint8_t blob_data[] = {\n".as_ptr(), rt::va!());
        Self::WriteBinaryContentsAsCArray(fp, blob);
        rt::fprintf(fp, c"};\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"static const int blob_size = %d;\n".as_ptr(), rt::va!(blob.length()));
        rt::fprintf(fp, c"static const v8::StartupData blob =\n".as_ptr(), rt::va!());
        rt::fprintf(fp, c"{ (const char*) blob_data, blob_size };\n".as_ptr(), rt::va!());
    }

    #[inline]
    pub unsafe fn WriteBinaryContentsAsCArray(fp: *mut _IO_FILE, blob: base_Vector_d161b<u8>) {
        let mut i: i32 = 0;
        while i < blob.length() {
            if (i & 0x1F) == 0x1F {
                rt::fprintf(fp, c"\n".as_ptr(), rt::va!());
            }
            if i > 0 {
                rt::fprintf(fp, c",".as_ptr(), rt::va!());
            }
            rt::fprintf(fp, c"%u".as_ptr(), rt::va!(*blob.at(i as usize) as i32));
            i = i.wrapping_add(1);
        }
        rt::fprintf(fp, c"\n".as_ptr(), rt::va!());
    }

    #[inline]
    pub unsafe fn GetFileDescriptorOrDie(filename: *const i8) -> *mut _IO_FILE {
        let fp = OS::FOpen(filename, c"wb".as_ptr());
        if fp.is_null() {
            PrintF(c"Unable to open file \"%s\" for writing.\n".as_ptr(), rt::va!(filename));
            exit(1);
        }
        fp
    }
}

pub unsafe fn GetExtraCode(filename: *mut i8, description: *const i8) -> unique_ptr_i8_array {
    if filename.is_null() || rt::strlen(filename) == 0 {
        return unique_ptr_i8_array::new_default_delete_i8_array_0(std::ptr::null_mut::<rt::c_void>());
    }
    rt::printf(c"Loading script for %s: %s\n".as_ptr(), rt::va!(description, filename));
    let file = OS::FOpen(filename, c"rb".as_ptr());
    if file.is_null() {
        rt::fprintf(*stderr.p(), c"Failed to open '%s': errno %d\n".as_ptr(), rt::va!(filename, *__errno_location()));
        exit(1);
    }
    fseek(file, 0, 2);
    let size = ftell(file) as usize;
    rewind(file);
    let chars = rt::operator_new(rt::array_size::<i8>(size.wrapping_add(1), 0)) as *mut i8;
    *chars.add(size) = 0;
    let mut i: usize = 0;
    while i < size {
        let read = fread(chars.add(i) as *mut rt::c_void, 1, size.wrapping_sub(i), file);
        if ferror(file) != 0 {
            rt::fprintf(
                *stderr.p(),
                c"Failed to read '%s': errno %d\n".as_ptr(),
                rt::va!(filename, *__errno_location()),
            );
            exit(1);
        }
        i = i.wrapping_add(read);
    }
    Fclose(file);
    unique_ptr_i8_array::new_445(chars)
}

pub unsafe fn CreateSnapshotDataBlob(
    snapshot_creator: *mut SnapshotCreator,
    embedded_source: *const i8,
) -> StartupData {
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::Start(&raw mut timer);
    let result = CreateSnapshotDataBlobInternal_SnapshotCreator_ref(
        snapshot_creator_function_code_handling::kClear,
        embedded_source,
        snapshot_creator,
        Snapshot::kDefaultSerializerFlags,
    );
    if (*v8_flags.p()).profile_deserialization.to_bool() {
        PrintF(
            c"[Creating snapshot took %0.3f ms]\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
    }
    ElapsedTimer::Stop(&raw mut timer);
    result
}

pub unsafe fn WarmUpSnapshotDataBlob(cold_snapshot_blob: StartupData, warmup_source: *const i8) -> StartupData {
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::Start(&raw mut timer);
    let result = WarmUpSnapshotDataBlobInternal(cold_snapshot_blob, warmup_source);
    if (*v8_flags.p()).profile_deserialization.to_bool() {
        PrintF(
            c"Warming up snapshot took %0.3f ms\n".as_ptr(),
            rt::va!(TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer))),
        );
    }
    ElapsedTimer::Stop(&raw mut timer);
    result
}

pub unsafe fn WriteEmbeddedFile(writer: *mut EmbeddedFileWriter) {
    let embedded_blob = EmbeddedData::FromBlob();
    EmbeddedFileWriter::WriteEmbedded(writer, &raw const embedded_blob);
}

pub static counter_map_: rt::Global<*mut map_string_i32> = rt::Global::new(std::ptr::null_mut::<map_string_i32>());

pub unsafe fn MaybeSetCounterFunction(isolate: *mut Isolate) {
    // If --native-code-counters is on then we enable all counters to make
    // sure we generate code to increment them from the snapshot.
    //
    // Note: For the sake of the mksnapshot, the counter function must only
    // return distinct addresses for each counter s.t. the serializer can properly
    // distinguish between them. In theory it should be okay to just return an
    // incremented int value each time this function is called, but we play it
    // safe and return a real distinct memory location tied to every counter name.
    if (*v8_flags.p()).native_code_counters.to_bool() {
        let p_1 = rt::operator_new(size_of::<map_string_i32>()) as *mut map_string_i32;
        map_string_i32::ctor(p_1);
        *counter_map_.p() = p_1;
        Isolate::SetCounterFunction(
            isolate,
            MaybeSetCounterFunction_Lambda::to_fn(&MaybeSetCounterFunction_Lambda { _empty: 0 }),
        );
    }
}

impl MaybeSetCounterFunction_Lambda {
    #[inline]
    pub unsafe fn __invoke(name: *const i8) -> *mut i32 { Self::call(std::ptr::null::<Self>(), name) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const i8) -> *mut i32> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, mut name: *const i8) -> *mut i32 {
        let map_entry = map_string_i32::find_i8_ptr_ref(*counter_map_.p(), &raw const name);
        if __Cr_op_eq_T_T_414b9::<
            basic_string<i8>,
            i32,
            __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
        >(
            map_entry,
            map_string_i32::end::<__Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>>(
                *counter_map_.p(),
            ),
        ) {
            map_string_i32::emplace_i8_ptr_ref_i32(*counter_map_.p(), &raw mut name, &mut 0);
        }
        map_string_i32::at_i8_ptr_ref_0(*counter_map_.p(), &raw mut name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeSetCounterFunction_Lambda {
    pub _empty: u8,
}

pub unsafe fn main_(mut argc: i32, argv: *mut *mut i8) -> i32 {
    // Make mksnapshot runs predictable to create reproducible snapshots.
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).predictable, true);
    // Disable ICs globally in mksnapshot to avoid problems with Code handlers.
    // See https://crbug.com/345280736.
    // TODO(jgruber): Re-enable once a better fix is available.
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).use_ic, false);
    // Print the usage if an error occurs when parsing the command line
    // flags or if the help flag is set.
    let mut usage = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_7, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_3.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_4.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_5.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                    t_6.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_3740(
                                                            t_7.p(),
                                                            c"Usage: ".as_ptr(),
                                                            {
                                                                <basic_string<i8>>::ctor_0(
                                                                    t_8.p(),
                                                                    *argv.add(0),
                                                                    rt::zeroed!(allocator<i8>),
                                                                );
                                                                t_8.live()
                                                            },
                                                        );
                                                        t_7.live()
                                                    },
                                                    c" [--startup-src=file]".as_ptr(),
                                                );
                                                t_6.live()
                                            },
                                            c" [--startup-blob=file]".as_ptr(),
                                        );
                                        t_5.live()
                                    },
                                    c" [--embedded-src=file]".as_ptr(),
                                );
                                t_4.live()
                            },
                            c" [--embedded-variant=label]".as_ptr(),
                        );
                        t_3.live()
                    },
                    c" [--static-roots-src=file]".as_ptr(),
                );
                t_2.live()
            },
            c" [--target-arch=arch]".as_ptr(),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut usage,
            t_1.live(),
            c" [--target-os=os] [extras]\n\n".as_ptr(),
        );
    }
    let _usage = rt::guard(&raw mut usage);
    let result = FlagList::SetFlagsFromCommandLine(
        &raw mut argc,
        argv,
        true,
        FlagList_HelpOptions::new(
            FlagList_HelpOptions::kExit,
            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const usage),
        ),
    );
    if result > 0 || argc > 3 {
        PrintF__IO_FILE_ptr(
            *stdout.p(),
            c"%s".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const usage)),
        );
        return result;
    }
    CpuFeatures::Probe(true);
    if !V8::InitializeICUDefaultLocation(*argv.add(0), std::ptr::null::<i8>()) {
        PrintF__IO_FILE_ptr(*stderr.p(), c"%s: Failed to initialize ICU\n".as_ptr(), rt::va!(*argv.add(0)));
        return 1;
    }
    let mut platform = NewDefaultPlatform(
        0,
        idle_task_support::kDisabled,
        in_process_stack_dumping::kDisabled,
        __Cr_unique_ptr_TracingController_f7ec3::new_157(),
        priority_mode::kDontApply,
    );
    let _platform = rt::guard(&raw mut platform);
    V8::InitializePlatform(platform.get());
    V8::Initialize();
    {
        *SetupIsolateDelegate_write_static_roots.p() = Some(StaticRootsTableGen::write_rust);
        let mut snapshot_writer = SnapshotFileWriter::new();
        SnapshotFileWriter::SetSnapshotFile(&raw mut snapshot_writer, (*v8_flags.p()).startup_src.to_i8_ptr());
        SnapshotFileWriter::SetStartupBlobFile(&raw mut snapshot_writer, (*v8_flags.p()).startup_blob.to_i8_ptr());
        rt::local!(embedded_writer, EmbeddedFileWriter);
        EmbeddedFileWriter::ctor(embedded_writer);
        let _embedded_writer = rt::guard(embedded_writer);
        EmbeddedFileWriter::SetEmbeddedFile(embedded_writer, (*v8_flags.p()).embedded_src.to_i8_ptr());
        EmbeddedFileWriter::SetEmbeddedVariant(embedded_writer, (*v8_flags.p()).embedded_variant.to_i8_ptr());
        EmbeddedFileWriter::SetTargetArch(embedded_writer, (*v8_flags.p()).target_arch.to_i8_ptr());
        EmbeddedFileWriter::SetTargetOs(embedded_writer, (*v8_flags.p()).target_os.to_i8_ptr());
        let mut embed_script =
            GetExtraCode(if argc >= 2 { *argv.add(1) } else { std::ptr::null_mut::<i8>() }, c"embedding".as_ptr());
        let _embed_script = rt::guard(&raw mut embed_script);
        let mut warmup_script =
            GetExtraCode(if argc >= 3 { *argv.add(2) } else { std::ptr::null_mut::<i8>() }, c"warm up".as_ptr());
        let _warmup_script = rt::guard(&raw mut warmup_script);
        let mut blob: StartupData;
        {
            let isolate = Isolate::Allocate();
            MaybeSetCounterFunction(isolate);
            // The isolate contains data from builtin compilation that needs
            // to be written out if builtins are embedded.
            let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
            crate::src::execution::isolate::Isolate::RegisterEmbeddedFileWriter(
                i_isolate,
                embedded_writer as *mut EmbeddedFileWriterInterface,
            );
            let mut array_buffer_allocator =
                unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
            let _array_buffer_allocator = rt::guard(&raw mut array_buffer_allocator);
            rt::local!(create_params, Isolate_CreateParams);
            Isolate_CreateParams::ctor(create_params);
            let _create_params = rt::guard(create_params);
            (*create_params).array_buffer_allocator = array_buffer_allocator.get();
            // Set code range such that relative jumps for builtins to
            // builtin calls in the snapshot are possible.
            let code_range_size_mb: usize = if kMaximalCodeRangeSize == 0 {
                kMaxPCRelativeCodeRangeInMB
            } else {
                (kMaximalCodeRangeSize / MB as usize).min(kMaxPCRelativeCodeRangeInMB)
            };
            ResourceConstraints::set_code_range_size_in_bytes(
                &raw mut (*create_params).constraints,
                code_range_size_mb.wrapping_mul(MB as usize),
            );
            {
                rt::local!(creator, SnapshotCreator);
                SnapshotCreator::ctor_Isolate_ptr_CreateParams_ref(creator, isolate, create_params);
                let _creator = rt::guard(creator);
                blob = CreateSnapshotDataBlob(creator, embed_script.get());
                WriteEmbeddedFile(embedded_writer);
                StaticRootsTableGen::write_text(i_isolate, c"static-roots.txt".as_ptr());
                if !(*v8_flags.p()).builtins_effects_src.to_i8_ptr().is_null() {
                    BuiltinsEffectsAnalyzer::Write(
                        crate::src::execution::isolate::Isolate::builtins_effects_analyzer(i_isolate),
                        (*v8_flags.p()).builtins_effects_src.to_i8_ptr(),
                    );
                }
                if !crate::src::execution::isolate::Isolate::builtins_effects_analyzer(i_isolate).is_null() {
                    BuiltinsEffectsAnalyzer::TearDown(i_isolate);
                }
            }
            Isolate::Dispose(isolate);
        }
        if warmup_script.__Cr_to_bool_const_66439() {
            let cold = blob;
            blob = WarmUpSnapshotDataBlob(cold, warmup_script.get());
            if !(cold.data as *mut i8).is_null() {
                rt::operator_delete(cold.data as *mut rt::c_void);
            }
        }
        let p_9 = *counter_map_.p();
        if !p_9.is_null() {
            map_string_i32::__Cr_dtor_10063(p_9);
            rt::operator_delete(p_9 as *mut rt::c_void);
        }
        rt::check!(!blob.data.is_null(), V8_Fatal, c"blob.data");
        SnapshotFileWriter::WriteSnapshot(&raw const snapshot_writer, blob);
        if !(blob.data as *mut i8).is_null() {
            rt::operator_delete(blob.data as *mut rt::c_void);
        }
    }
    V8::Dispose();
    V8::DisposePlatform();
    0
}
