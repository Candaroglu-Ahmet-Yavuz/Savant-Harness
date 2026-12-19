import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";
import DashboardPage from "./components/DashboardPage.svelte";
import CalendarPage from "./components/CalendarPage.svelte";

const view = location.hash === "#dashboard" ? DashboardPage : location.hash === "#calendar" ? CalendarPage : App;
const app = mount(view, { target: document.getElementById("app")! });

export default app;
