require 'fiddle/import'
module RMem
  extend Fiddle::Importer
  dlload ENV.fetch('RMEM_LIBRARY', 'librmojo_memory.so')
  extern 'long long rmem_alloc(long long)'
  extern 'long long rmem_free(long long)'
  extern 'long long rmem_get(long long, long long)'
  extern 'long long rmem_memset(long long, long long, long long, long long)'
end
h = RMem.rmem_alloc(8)
raise "alloc failed: #{h}" if h < 0
begin
  status = RMem.rmem_memset(h, 0, 65, 8)
  raise "memset failed: #{status}" if status < 0
  puts RMem.rmem_get(h, 0)
ensure
  RMem.rmem_free(h)
end
