<template>
    <div class="py-16 md:py-24 bg-gray-50 dark:bg-gray-950 overflow-hidden">
        <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="relative"> <!-- Diagram Container -->
                <div class="flex flex-col lg:flex-row items-center justify-center gap-8 lg:gap-12">
                    <!-- Home Server Section -->
                    <div class="relative z-10">
                        <div
                            class="p-6 bg-white border border-gray-200 rounded-xl shadow-xl dark:bg-gray-900 dark:border-gray-700 w-80">
                            <div class="flex items-center gap-x-3 mb-6">
                                <div
                                    class="flex justify-center items-center size-12 bg-gray-100 text-gray-600 rounded-lg dark:bg-gray-800 dark:text-gray-400">
                                    <UIcon name="i-lucide-server" class="size-7" />
                                </div>
                                <div>
                                    <h4 class="font-bold text-lg text-gray-800 dark:text-white">Home Server</h4> <code
                                        class="text-xs bg-gray-100 dark:bg-gray-800 px-2 py-1 rounded text-gray-500">192.168.1.1</code>
                                </div>
                            </div> <!-- Internal Services Grid -->
                            <div class="grid grid-cols-2 gap-3"> <!-- Service 1 -->
                                <div
                                    class="p-3 bg-gray-50 dark:bg-gray-800/50 rounded-lg border border-gray-100 dark:border-gray-700/50 flex flex-col items-center gap-2">
                                    <div
                                        class="size-8 rounded-full bg-blue-100 text-blue-600 dark:bg-blue-900/30 dark:text-blue-400 flex items-center justify-center">
                                        <UIcon name="i-lucide-app-window" class="size-4" />
                                    </div> <span class="text-xs font-medium text-gray-600 dark:text-gray-300">App
                                        1</span>
                                </div> <!-- Service 2 -->
                                <div
                                    class="p-3 bg-gray-50 dark:bg-gray-800/50 rounded-lg border border-gray-100 dark:border-gray-700/50 flex flex-col items-center gap-2">
                                    <div
                                        class="size-8 rounded-full bg-green-100 text-green-600 dark:bg-green-900/30 dark:text-green-400 flex items-center justify-center">
                                        <UIcon name="i-lucide-database" class="size-4" />
                                    </div> <span class="text-xs font-medium text-gray-600 dark:text-gray-300">DB</span>
                                </div> <!-- Service 3 -->
                                <div
                                    class="p-3 bg-gray-50 dark:bg-gray-800/50 rounded-lg border border-gray-100 dark:border-gray-700/50 flex flex-col items-center gap-2">
                                    <div
                                        class="size-8 rounded-full bg-purple-100 text-purple-600 dark:bg-purple-900/30 dark:text-purple-400 flex items-center justify-center">
                                        <UIcon name="i-lucide-code-2" class="size-4" />
                                    </div> <span class="text-xs font-medium text-gray-600 dark:text-gray-300">API</span>
                                </div> <!-- Service 4 -->
                                <div
                                    class="p-3 bg-gray-50 dark:bg-gray-800/50 rounded-lg border border-gray-100 dark:border-gray-700/50 flex flex-col items-center gap-2">
                                    <div
                                        class="size-8 rounded-full bg-orange-100 text-orange-600 dark:bg-orange-900/30 dark:text-orange-400 flex items-center justify-center">
                                        <UIcon name="i-lucide-layout-dashboard" class="size-4" />
                                    </div> <span
                                        class="text-xs font-medium text-gray-600 dark:text-gray-300">Dash</span>
                                </div>
                            </div>
                        </div>
                    </div> <!-- Connection 1 -->
                    <div class="hidden lg:flex items-center justify-center w-24 relative">
                        <div class="h-0.5 w-full bg-gray-200 dark:bg-gray-800 relative overflow-hidden rounded-full">
                            <div
                                class="absolute inset-0 bg-gradient-to-r from-transparent via-blue-500 to-transparent w-1/2 h-full animate-flow">
                            </div>
                        </div>
                        <div
                            class="absolute right-0 -top-1.5 size-3 border-t-2 border-r-2 border-gray-300 dark:border-gray-700 rotate-45">
                        </div>
                    </div> <!-- LocalRun Section -->
                    <div class="relative z-10">
                        <div
                            class="p-6 bg-white border border-gray-200 rounded-xl shadow-xl dark:bg-gray-900 dark:border-gray-700 w-64 flex flex-col items-center text-center">
                            <div class="mb-4 relative">
                                <div class="absolute inset-0 bg-blue-500/20 blur-xl rounded-full"></div> <img
                                    src="/dark.png" class="h-16 w-16 relative z-10 dark:hidden" alt="LocalRun" /> <img
                                    src="/white.png" class="h-16 w-16 relative z-10 hidden dark:block" alt="LocalRun" />
                            </div>
                            <h3 class="text-xl font-bold text-gray-900 dark:text-white mb-1">LocalRun</h3>
                            <div class="flex items-center gap-1.5 text-sm text-gray-500 dark:text-gray-400 mb-4">
                                <Icon name="simple-icons:docker" class="size-4 text-blue-500" /> <span>Container</span>
                            </div>
                            <div class="w-full pt-4 border-t border-gray-100 dark:border-gray-800">
                                <p class="text-xs text-gray-500 mb-2">Tunnel Provider</p>
                                <div
                                    class="flex items-center justify-center gap-2 px-3 py-1.5 bg-orange-50 dark:bg-orange-900/10 text-orange-600 dark:text-orange-400 rounded-lg border border-orange-100 dark:border-orange-900/20">
                                    <Icon name="simple-icons:cloudflare" class="size-4" /> <span
                                        class="font-medium text-sm">Cloudflare</span>
                                </div>
                            </div>
                        </div>
                    </div> <!-- Connection 2 -->
                    <div class="hidden lg:flex items-center justify-center w-24 relative">
                        <div class="h-0.5 w-full bg-gray-200 dark:bg-gray-800 relative overflow-hidden rounded-full">
                            <div class="absolute inset-0 bg-gradient-to-r from-transparent via-blue-500 to-transparent w-1/2 h-full animate-flow"
                                style="animation-delay: 0.5s;"></div>
                        </div>
                        <div
                            class="absolute right-0 -top-1.5 size-3 border-t-2 border-r-2 border-gray-300 dark:border-gray-700 rotate-45">
                        </div>
                    </div> <!-- Public URLs Section -->
                    <div class="relative z-10 flex flex-col gap-4"> <!-- URL Card 1 -->
                        <div
                            class="p-3 pl-4 bg-white border border-gray-200 rounded-xl shadow-md dark:bg-gray-900 dark:border-gray-700 flex items-center gap-3 w-64 hover:-translate-y-1 transition-transform duration-300">
                            <div
                                class="flex justify-center items-center size-8 bg-green-100 text-green-600 rounded-lg dark:bg-green-900/30 dark:text-green-400">
                                <UIcon name="i-lucide-globe" class="size-4" />
                            </div>
                            <div class="flex flex-col"> <span
                                    class="text-sm font-bold text-gray-800 dark:text-white">app.misitio.com</span> <span
                                    class="text-[10px] text-green-600 dark:text-green-400 flex items-center gap-1">
                                    <span class="size-1.5 rounded-full bg-green-500"></span> Online </span> </div>
                        </div> <!-- URL Card 2 -->
                        <div
                            class="p-3 pl-4 bg-white border border-gray-200 rounded-xl shadow-md dark:bg-gray-900 dark:border-gray-700 flex items-center gap-3 w-64 hover:-translate-y-1 transition-transform duration-300 delay-75">
                            <div
                                class="flex justify-center items-center size-8 bg-blue-100 text-blue-600 dark:bg-blue-900/30 dark:text-blue-400">
                                <UIcon name="i-lucide-code" class="size-4" />
                            </div>
                            <div class="flex flex-col"> <span
                                    class="text-sm font-bold text-gray-800 dark:text-white">api.misitio.com</span> <span
                                    class="text-[10px] text-green-600 dark:text-green-400 flex items-center gap-1">
                                    <span class="size-1.5 rounded-full bg-green-500"></span> Online </span> </div>
                        </div> <!-- URL Card 3 -->
                        <div
                            class="p-3 pl-4 bg-white border border-gray-200 rounded-xl shadow-md dark:bg-gray-900 dark:border-gray-700 flex items-center gap-3 w-64 hover:-translate-y-1 transition-transform duration-300 delay-100">
                            <div
                                class="flex justify-center items-center size-8 bg-purple-100 text-purple-600 dark:bg-purple-900/30 dark:text-purple-400">
                                <UIcon name="i-lucide-lock" class="size-4" />
                            </div>
                            <div class="flex flex-col"> <span
                                    class="text-sm font-bold text-gray-800 dark:text-white">secure.link</span> <span
                                    class="text-[10px] text-purple-600 dark:text-purple-400 flex items-center gap-1">
                                    <span class="size-1.5 rounded-full bg-purple-500"></span> Auth Required </span>
                            </div>
                        </div> <!-- URL Card 4 -->
                        <div
                            class="p-3 pl-4 bg-white border border-gray-200 rounded-xl shadow-md dark:bg-gray-900 dark:border-gray-700 flex items-center gap-3 w-64 hover:-translate-y-1 transition-transform duration-300 delay-150">
                            <div
                                class="flex justify-center items-center size-8 bg-gray-100 text-gray-600 rounded-lg dark:bg-gray-800 dark:text-gray-400">
                                <UIcon name="i-lucide-terminal" class="size-4" />
                            </div>
                            <div class="flex flex-col"> <span
                                    class="text-sm font-bold text-gray-800 dark:text-white">ssh.access</span> <span
                                    class="text-[10px] text-gray-500 dark:text-gray-400 flex items-center gap-1"> <span
                                        class="size-1.5 rounded-full bg-gray-400"></span> Private </span> </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>
<style scoped>
@keyframes flow {
    0% {
        transform: translateX(-100%);
    }

    100% {
        transform: translateX(200%);
    }
}

.animate-flow {
    animation: flow 2s linear infinite;
}
</style>
