// This is a basic Vite config file that sets up a React project with a custom Babel plugin.
// It uses the `babel-plugin-react-compiler` to optimize React code during the build process.
// Created by npm installing the necessary dependencies.
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// https://vite.dev/config/
export default defineConfig({
  plugins: [
    react({
      babel: {
        plugins: [['babel-plugin-react-compiler']],
      },
    }),
  ],
})
