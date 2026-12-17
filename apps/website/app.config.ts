export default defineAppConfig({
    ui: {
        colors: {
            primary: 'blue',
            secondary: 'gray',
            neutral: 'gray', // Override neutral with gray
        },
        button: {
            color: {
                gray: {
                    solid: 'bg-gray-900 dark:bg-gray-50 text-white dark:text-gray-900 hover:bg-gray-800 dark:hover:bg-gray-200',
                }
            }
        }
    },

    docus: {
        title: 'LocalRun - Secure Local Tunneling',
        description: 'The all-in-one solution to securely tunnel your local apps',

        image: '/dark.png',

        socials: {
            github: 'https://github.com/localrunapp/localrun',
        },

        header: {
            logo: {
                light: '/dark.png',
                dark: '/white.png',
            },
            title: 'Localrun',
            showTitle: true,
            colorMode: true,
        },

        aside: {
            level: 0,
            collapsed: false,
        },

        main: {
            padded: true,
            fluid: false,
        },

        footer: {
            credits: {
                text: '© 2025 Localrun. All rights reserved. • Hecho en Chile 🇨🇱 ❤️',
                href: '',
            },
            textLinks: [],
            iconLinks: [],
        },
    },
})
