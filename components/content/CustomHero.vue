<template>
  <div class="relative overflow-hidden" @mousemove="handleMouseMove" ref="heroContainer">
    <!-- Background Effect -->
    <div class="absolute inset-0 z-0">
      <!-- Base dotted pattern -->
      <div
        class="absolute inset-0 bg-white dark:bg-gray-900 bg-[radial-gradient(#9ca3af_1px,transparent_1px)] dark:bg-[radial-gradient(#374151_1px,transparent_1px)] [background-size:20px_20px] [mask-image:linear-gradient(to_bottom,transparent,black_40%,transparent)]">
      </div>
      <!-- Interactive blue glow layer -->
      <div
        class="absolute inset-0 bg-[radial-gradient(#93c5fd_1px,transparent_1px)] dark:bg-[radial-gradient(#3b82f6_1px,transparent_1px)] [background-size:20px_20px] [mask-image:linear-gradient(to_bottom,transparent,black_40%,transparent)] opacity-0 dark:opacity-0 transition-opacity duration-300"
        :style="glowStyle" ref="glowLayer">
      </div>
      <!-- Interactive larger dots layer (center) -->
      <div
        class="absolute inset-0 bg-[radial-gradient(#93c5fd_1.5px,transparent_1px)] dark:bg-[radial-gradient(#3b82f6_1.5px,transparent_1px)] [background-size:20px_20px] [mask-image:linear-gradient(to_bottom,transparent,black_40%,transparent)] opacity-0 dark:opacity-0 transition-opacity duration-300"
        :style="magnifyStyle" ref="magnifyLayer">
      </div>
    </div>
    <!-- End Background Effect -->

    <div class="pt-10 md:pt-15 pb-14 md:pb-20 relative z-10">
      <div class="max-w-7xl px-8 mx-auto">
        <!-- Grid -->
        <div class="mb-4 md:mb-8 grid md:grid-cols-12 items-center gap-y-12 gap-x-5 lg:gap-x-8">
          <div class="md:col-span-7">
            <p class="mb-3 md:mb-4 font-mono text-sm text-gray-500 dark:text-gray-400">
              {{ version }}
            </p>

            <h1 class="font-bold text-gray-600 text-4xl md:text-5xl lg:text-6xl dark:text-white" v-html="title"></h1>

            <p class="mt-5 text-sm md:text-lg text-gray-600 dark:text-gray-200">
              {{ description }}
            </p>

            <div class="mt-5 flex flex-wrap items-center gap-2">
              <UButton :to="primaryButton.to" color="primary" size="lg" class="shadow-md hover:shadow-none">
                {{ primaryButton.text }}
              </UButton>
              <UButton :to="secondaryButton.to" color="neutral" variant="ghost" size="lg"
                trailing-icon="i-lucide-arrow-right">
                {{ secondaryButton.text }}
              </UButton>
            </div>

            <!-- Docker Command -->
            <div v-if="dockerCommand" class="mt-6 relative max-w-2xl">
              <div
                class="group relative flex items-start gap-x-3 bg-gray-100 border border-gray-200 rounded-lg p-4 px-5 dark:bg-white/10 dark:border-white/10 hover:border-blue-500 dark:hover:border-blue-500 transition-colors">
                <pre
                  class="font-mono text-xs md:text-sm text-gray-800 dark:text-white font-medium overflow-x-auto flex-1"><code>{{ formattedDockerCommand }}</code></pre>
                <button type="button" @click="copyDockerCommand"
                  class="p-2 inline-flex justify-center items-center gap-x-2 rounded-lg border border-transparent text-gray-500 hover:bg-gray-200 disabled:opacity-50 disabled:pointer-events-none dark:text-gray-400 dark:hover:bg-white/10 focus:outline-none focus:bg-gray-200 dark:focus:bg-white/10 transition">
                  <UIcon name="i-lucide-copy" class="size-4" />
                </button>

                <!-- Toast Notification -->
                <Transition enter-active-class="transition ease-out duration-200"
                  enter-from-class="opacity-0 translate-y-1" enter-to-class="opacity-100 translate-y-0"
                  leave-active-class="transition ease-in duration-150" leave-from-class="opacity-100 translate-y-0"
                  leave-to-class="opacity-0 translate-y-1">
                  <div v-if="showCopiedToast"
                    class="absolute -top-12 right-0 px-3 py-2 bg-green-600 text-white text-sm font-medium rounded-lg shadow-lg flex items-center gap-x-2">
                    <UIcon name="i-lucide-check" class="size-4" />
                    Copied!
                  </div>
                </Transition>
              </div>
            </div>

            <!-- Supported Providers -->
            <div class="mt-4 flex flex-col gap-y-2">
              <p class="text-xs font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wide">
                Supported Providers
              </p>
              <div class="flex flex-wrap items-center gap-3">
                <div
                  class="px-3 py-1.5 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg flex items-center gap-x-2">
                  <Icon name="simple-icons:cloudflare" class="size-4 text-orange-500" />
                  <span class="text-sm font-medium text-gray-700 dark:text-gray-300">Cloudflare</span>
                </div>
                <div
                  class="px-3 py-1.5 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg flex items-center gap-x-2">
                  <Icon name="simple-icons:ngrok" class="size-4 text-blue-600" />
                  <span class="text-sm font-medium text-gray-700 dark:text-gray-300">Ngrok</span>
                </div>
                <div
                  class="px-3 py-1.5 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg flex items-center gap-x-2">
                  <Icon name="simple-icons:namecheap" class="size-4 text-orange-600" />
                  <span class="text-sm font-medium text-gray-700 dark:text-gray-300">Namecheap</span>
                </div>
                <div
                  class="px-3 py-1.5 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg flex items-center gap-x-2">
                  <Icon name="i-lucide-network" class="size-4 text-purple-600" />
                  <span class="text-sm font-medium text-gray-700 dark:text-gray-300">Localtunnel</span>
                </div>
                <div
                  class="px-3 py-1.5 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg flex items-center gap-x-2">
                  <Icon name="i-lucide-globe" class="size-4 text-green-600" />
                  <span class="text-sm font-medium text-gray-700 dark:text-gray-300">DuckDNS</span>
                </div>
              </div>
            </div>
          </div>
          <!-- End Col -->

          <div class="hidden md:block md:col-span-4 pl-20">
            <!-- Hero Cards -->
            <div class="w-full space-y-6">
              <!-- Secure Tunnel Card -->
              <div
                class="p-4 bg-white border border-gray-200 rounded-xl shadow-lg dark:bg-gray-900 dark:border-gray-700">
                <div class="flex items-center gap-x-3 mb-4">
                  <div
                    class="flex justify-center items-center size-10 bg-green-100 text-green-600 rounded-lg dark:bg-green-900/30 dark:text-green-400">
                    <UIcon name="i-lucide-shield-check" class="size-6" />
                  </div>
                  <div>
                    <h4 class="font-medium text-gray-800 dark:text-white">Secure Tunnel</h4>
                    <p class="text-xs text-gray-500 dark:text-gray-400">Cloudflare Connected</p>
                  </div>
                </div>
                <div class="flex items-center gap-x-2">
                  <span class="relative flex size-2">
                    <span
                      class="animate-ping absolute inline-flex h-full w-full rounded-full bg-green-400 opacity-75"></span>
                    <span class="relative inline-flex rounded-full size-2 bg-green-500"></span>
                  </span>
                  <span class="text-sm text-gray-600 dark:text-gray-400">Online</span>
                </div>
              </div>
              <!-- End Secure Tunnel Card -->

              <!-- Web Terminal Card -->
              <div
                class="mt-5 p-4 bg-white border border-gray-200 rounded-xl shadow-lg dark:bg-gray-900 dark:border-gray-700">
                <div class="flex items-center gap-x-3 mb-4">
                  <div
                    class="flex justify-center items-center size-10 bg-blue-100 text-blue-600 rounded-lg dark:bg-blue-900/30 dark:text-blue-400">
                    <UIcon name="i-lucide-terminal" class="size-6" />
                  </div>
                  <div>
                    <h4 class="font-medium text-gray-800 dark:text-white">Web Terminal</h4>
                    <p class="text-xs text-gray-500 dark:text-gray-400">Direct Host Access</p>
                  </div>
                </div>
                <div class="flex items-center gap-x-2">
                  <span class="relative flex size-2">
                    <span class="relative inline-flex rounded-full size-2 bg-blue-500"></span>
                  </span>
                  <span class="text-sm text-gray-600 dark:text-gray-400">Ready</span>
                </div>
              </div>
              <!-- End Web Terminal Card -->

              <!-- No Installations Card -->
              <div
                class="mt-5 p-4 bg-white border border-gray-200 rounded-xl shadow-lg dark:bg-gray-900 dark:border-gray-700">
                <div class="flex items-center gap-x-3 mb-4">
                  <div
                    class="flex justify-center items-center size-10 bg-purple-100 text-purple-600 rounded-lg dark:bg-purple-900/30 dark:text-purple-400">
                    <UIcon name="i-lucide-box" class="size-6" />
                  </div>
                  <div>
                    <h4 class="font-medium text-gray-800 dark:text-white">No Installations</h4>
                    <p class="text-xs text-gray-500 dark:text-gray-400">Runs over Docker</p>
                  </div>
                </div>
                <div class="flex items-center gap-x-2">
                  <span class="relative flex size-2">
                    <span class="relative inline-flex rounded-full size-2 bg-purple-500"></span>
                  </span>
                  <span class="text-sm text-gray-600 dark:text-gray-400">Portable</span>
                </div>
              </div>
              <!-- End No Installations Card -->
            </div>
          </div>
          <!-- End Col -->
        </div>
        <!-- End Grid -->



        <div class="space-y-2">
          <div class="relative pt-4 md:pt-6 overflow-hidden">
            <!-- Tab Nav -->
            <div class="flex gap-1 overflow-x-auto pb-2">
              <button
                class="px-3 py-2 bg-gray-200 dark:bg-gray-800 rounded-full text-sm font-medium text-gray-800 dark:text-white">Dashboard</button>
              <button
                class="px-3 py-2 hover:bg-gray-100 dark:hover:bg-gray-800 rounded-full text-sm font-medium text-gray-600 dark:text-gray-400">Tunnels</button>
              <button
                class="px-3 py-2 hover:bg-gray-100 dark:hover:bg-gray-800 rounded-full text-sm font-medium text-gray-600 dark:text-gray-400">Services</button>
            </div>
          </div>

          <!-- Browser Window -->
          <div
            class="p-1.5 md:p-3 bg-white/40 border border-white/50 rounded-xl shadow-lg dark:bg-white/[.05] dark:border-white/10">
            <!-- Header -->
            <div class="mb-1 h-4 md:h-6 flex items-center">
              <div class="flex gap-x-1.5 md:gap-x-2 px-2.5 md:px-3.5">
                <span
                  class="size-2.5 md:size-3 bg-red-400 border border-red-500 rounded-full shadow-inner dark:bg-red-600 dark:border-red-600"></span>
                <span
                  class="size-2.5 md:size-3 bg-yellow-400 border border-yellow-500 rounded-full shadow-inner dark:bg-yellow-600 dark:border-yellow-600"></span>
                <span
                  class="size-2.5 md:size-3 bg-green-400 border border-green-500 rounded-full shadow-inner dark:bg-green-600 dark:border-green-600"></span>
              </div>
            </div>
            <!-- Content (Placeholder) -->
            <div
              class="bg-gray-100 dark:bg-gray-800 rounded-lg aspect-video flex items-center justify-center text-gray-400 dark:text-gray-500">
              <span class="text-lg">App Screenshot Placeholder</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'

const props = defineProps({
  version: {
    type: String,
    default: 'v1.0'
  },
  title: {
    type: String,
    required: true
  },
  description: {
    type: String,
    required: true
  },
  primaryButton: {
    type: Object,
    required: true
  },
  secondaryButton: {
    type: Object,
    required: true
  },
  dockerCommand: {
    type: String,
    default: ''
  }
})

const showCopiedToast = ref(false)
const heroContainer = ref<HTMLElement | null>(null)
const glowLayer = ref<HTMLElement | null>(null)
const magnifyLayer = ref<HTMLElement | null>(null)
const mouseX = ref(0)
const mouseY = ref(0)

// Format Docker command with line breaks for display
const formattedDockerCommand = computed(() => {
  if (!props.dockerCommand) return ''

  // Manually format the command for better readability
  // Keep docker run -d -p on first line, then break at logical points
  return props.dockerCommand
    .replace('docker run -d', 'docker run -d -p 3006:3006 \\')
    .replace('-p 3006:3006', '')
    .replace('--restart', '\n  --restart')
    .replace('-v /var/run', '\n  -v /var/run')
    .replace('-v localrun-data', '\n  -v localrun-data')
    .replace('--privileged', '\n  --privileged')
    .trim()
})

// Compute the glow style based on mouse position
const glowStyle = computed(() => {
  return {
    maskImage: `radial-gradient(300px circle at ${mouseX.value}px ${mouseY.value}px, black, transparent)`,
    WebkitMaskImage: `radial-gradient(300px circle at ${mouseX.value}px ${mouseY.value}px, black, transparent)`,
  }
})

const magnifyStyle = computed(() => {
  return {
    maskImage: `radial-gradient(150px circle at ${mouseX.value}px ${mouseY.value}px, black, transparent)`,
    WebkitMaskImage: `radial-gradient(150px circle at ${mouseX.value}px ${mouseY.value}px, black, transparent)`,
  }
})

// Handle mouse movement
const handleMouseMove = (event: MouseEvent) => {
  if (!heroContainer.value) return

  const rect = heroContainer.value.getBoundingClientRect()
  mouseX.value = event.clientX - rect.left
  mouseY.value = event.clientY - rect.top

  // Show the glow layer when mouse is moving
  if (glowLayer.value) {
    glowLayer.value.style.opacity = '1'
  }
  if (magnifyLayer.value) {
    magnifyLayer.value.style.opacity = '1'
  }
}

// Copy command to clipboard (as single line, without backslashes)
const copyDockerCommand = async () => {
  try {
    await navigator.clipboard.writeText(props.dockerCommand)
    showCopiedToast.value = true
    setTimeout(() => {
      showCopiedToast.value = false
    }, 2000)
  } catch (err) {
    console.error('Failed to copy:', err)
  }
}
</script>
