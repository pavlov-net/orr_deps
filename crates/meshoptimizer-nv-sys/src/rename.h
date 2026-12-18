/* The fork's simplifier under its own names, so it links beside an upstream meshoptimizer build:
 * every symbol simplifier.cpp defines, and the allocator its header defines inline. */
#define meshopt_simplify meshopt_nv_simplify
#define meshopt_simplifyEdge meshopt_nv_simplifyEdge
#define meshopt_simplifyPoints meshopt_nv_simplifyPoints
#define meshopt_simplifyPrune meshopt_nv_simplifyPrune
#define meshopt_simplifyScale meshopt_nv_simplifyScale
#define meshopt_simplifySloppy meshopt_nv_simplifySloppy
#define meshopt_simplifyWithAttributes meshopt_nv_simplifyWithAttributes
#define meshopt_simplifyWithRecord meshopt_nv_simplifyWithRecord
#define meshopt_simplifyWithUpdate meshopt_nv_simplifyWithUpdate
#define meshopt_setAllocator meshopt_nv_setAllocator
#define meshopt_Allocator meshopt_nv_Allocator
