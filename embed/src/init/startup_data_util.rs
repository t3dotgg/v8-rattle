// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/startup-data-util.cc
// What libv8.so has in another form than src/init/startup_data_util.rs, or alone.

use super::*;

pub unsafe extern "C" fn free_startup_data_c() { free_startup_data() }

pub unsafe fn load_from_file(snapshot_blob: Ptr<i8>) {
    load(snapshot_blob, G_SNAPSHOT.p(), Some(V8::set_snapshot_data_blob_plain));
    atexit(Some(free_startup_data_c));
}
