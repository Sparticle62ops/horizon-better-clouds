//! Upstream `rendering/blaze3d/WritableBuffer.java`: writable GPU buffer;
//! data can change without recreating buffers, but data must always be a
//! fixed size.
//!
//! This Source Code Form is subject to the terms of the Mozilla Public
//! License, v. 2.0. If a copy of the MPL was not distributed with this
//! file, You can obtain one at https://mozilla.org/MPL/2.0/.
//! Rust translation by sparticle, upstream by Qendolin.

use crate::better_clouds_static;
use crate::rendering::blaze3d::renderpearl::{
    self, ByteBuffer, GpuBuffer, USAGE_COPY_DST,
};

pub struct WritableBuffer {
    buffer: ByteBuffer,
    gpu_buffer: GpuBuffer,
}

impl WritableBuffer {
    /// Upstream `WritableBuffer(String name, int capacity, int usage)`.
    pub fn new(name: &str, capacity: usize, usage: u32) -> WritableBuffer {
        let name_with_mod_id = format!("{}:{}", better_clouds_static::MODID, name);
        WritableBuffer {
            buffer: ByteBuffer::allocate_direct(capacity),
            gpu_buffer: renderpearl::create_buffer_capacity(
                name_with_mod_id,
                usage | USAGE_COPY_DST,
                capacity as i32,
            ),
        }
    }

    /// Upstream `gpuBuffer()`.
    pub fn gpu_buffer(&self) -> &GpuBuffer {
        &self.gpu_buffer
    }

    /// Upstream `write(Consumer<ByteBuffer> bufferFiller)`.
    pub fn write(&mut self, buffer_filler: &mut dyn FnMut(&mut ByteBuffer)) {
        self.buffer.clear();
        buffer_filler(&mut self.buffer);
        self.buffer.flip();
        renderpearl::write_to_buffer(self.gpu_buffer.slice(), &self.buffer);
    }

    /// Upstream `close()`.
    pub fn close(&self) {
        self.gpu_buffer.close();
    }
}
