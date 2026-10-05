import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css"
import {ConfigProvider} from '@lobehub/ui';
import {motion} from 'framer-motion';
import {ThemeProvider} from '@lobehub/ui';

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
        <ConfigProvider motion={motion as any}>
            <ThemeProvider themeMode="dark">
                <App/>
            </ThemeProvider>
        </ConfigProvider>
    </React.StrictMode>,
);
