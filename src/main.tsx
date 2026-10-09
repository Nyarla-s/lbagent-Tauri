import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css"
import {ConfigProvider} from '@lobehub/ui';
import {motion} from 'framer-motion';
import {ThemeProvider as LobeThemeProvider} from '@lobehub/ui';
import { ThemeProvider, useTheme } from './hooks/useTheme';

function ThemedApp() {
  const { themeMode } = useTheme();
  
  return (
    <LobeThemeProvider themeMode={themeMode}>
      <App/>
    </LobeThemeProvider>
  );
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
        <ConfigProvider motion={motion as any}>
            <ThemeProvider>
                <ThemedApp/>
            </ThemeProvider>
        </ConfigProvider>
    </React.StrictMode>,
);
